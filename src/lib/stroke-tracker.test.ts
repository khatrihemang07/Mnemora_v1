import { describe, expect, it } from 'vitest';
import { createStrokeTracker, type StrokeTarget, type TrackerWheel } from './stroke-tracker';

/** A pager stand-in that records what it was told; its step settles when `settle()` is called. */
function fakeTarget(
  o: { id?: string; depth?: number; prev?: boolean; next?: boolean; blocked?: boolean } = {},
) {
  const log: string[] = [];
  const pending: (() => void)[] = [];
  const target: StrokeTarget = {
    id: o.id,
    owns: () => o.depth ?? 1,
    neighbours: () => ({ prev: o.prev ?? true, next: o.next ?? true }),
    blocked: () => o.blocked ?? false,
    follow: (px) => log.push(`follow ${px}`),
    step: (dir) => {
      log.push(`step ${dir}`);
      return new Promise<void>((done) => pending.push(done));
    },
    spring: () => log.push('spring'),
  };
  const steps = () => log.filter((l) => l.startsWith('step'));
  /** Lets the oldest pending step settle. */
  const settle = async () => {
    pending.shift()?.();
    await flush();
  };
  return { target, log, steps, settle };
}

const flush = async () => {
  for (let i = 0; i < 5; i++) await Promise.resolve();
};

const wheel = (t: number, deltaX: number): TrackerWheel => ({
  t,
  deltaX,
  deltaY: 0,
  deltaMode: 0,
  shiftKey: false,
  altKey: false,
  ctrlKey: false,
  element: {},
  raw: {},
});

const noTimers = { setTimer: () => 0, clearTimer: () => {} };

/** A stroke of `n` events 16 ms apart from `t0`, with native phases as the Mac app sends them. */
function stroke(
  tracker: ReturnType<typeof createStrokeTracker>,
  t0: number,
  n: number,
  delta: number,
  native = true,
) {
  if (native) tracker.phase({ t: t0 - 1, phase: 'began', momentum: 'none' });
  for (let i = 0; i < n; i++) tracker.wheel(wheel(t0 + i * 16, delta));
  if (native) tracker.phase({ t: t0 + n * 16, phase: 'ended', momentum: 'none' });
}

describe('stroke tracker: one step per stroke', () => {
  it('delivers one step at 14 px and follows the fingers before it', () => {
    const tracker = createStrokeTracker(noTimers);
    const t = fakeTarget();
    tracker.register(t.target);
    expect(tracker.wheel(wheel(0, 5))).toBe(true);
    tracker.wheel(wheel(16, 5));
    expect(t.log).toEqual(['follow 5', 'follow 10']);
    tracker.wheel(wheel(32, 5));
    expect(t.steps()).toEqual(['step 1']);
  });

  it('a long stroke and its momentum step once', () => {
    const tracker = createStrokeTracker(noTimers);
    const t = fakeTarget();
    tracker.register(t.target);
    for (let i = 0; i < 40; i++) tracker.wheel(wheel(i * 16, Math.max(1, 20 - i)));
    expect(t.steps()).toEqual(['step 1']);
  });

  it('claims what it moves and leaves a blocked stroke alone', () => {
    const tracker = createStrokeTracker(noTimers);
    tracker.register(fakeTarget({ blocked: true }).target);
    expect(tracker.wheel(wheel(0, 30))).toBe(false);
  });

  it('does not step towards a missing neighbour', () => {
    const tracker = createStrokeTracker(noTimers);
    const t = fakeTarget({ next: false });
    tracker.register(t.target);
    for (let i = 0; i < 6; i++) tracker.wheel(wheel(i * 16, 10));
    expect(t.steps()).toEqual([]);
  });

  it('ignores a vertical stroke and a pinch', () => {
    const tracker = createStrokeTracker(noTimers);
    const t = fakeTarget();
    tracker.register(t.target);
    expect(tracker.wheel({ ...wheel(0, 0), deltaY: 30 })).toBe(false);
    expect(tracker.wheel({ ...wheel(100, 30), ctrlKey: true })).toBe(false);
    expect(t.log).toEqual([]);
  });

  it('a stroke short of 14 px springs back when the wheel goes quiet', () => {
    const timers: (() => void)[] = [];
    const tracker = createStrokeTracker({
      setTimer: (fn) => timers.push(fn),
      clearTimer: () => {},
    });
    const t = fakeTarget();
    tracker.register(t.target);
    tracker.wheel(wheel(0, 5));
    timers.at(-1)?.();
    expect(t.log).toEqual(['follow 5', 'spring']);
  });

  it('the innermost target owning the event takes the stroke', () => {
    const tracker = createStrokeTracker(noTimers);
    const page = fakeTarget({ depth: 2 });
    const bar = fakeTarget({ depth: 5 });
    tracker.register(bar.target);
    tracker.register(page.target);
    tracker.wheel(wheel(0, 20));
    expect(bar.steps()).toEqual(['step 1']);
    expect(page.steps()).toEqual([]);
  });
});

describe('stroke tracker: a remount in the middle of a stroke', () => {
  it('stroke A commits, the page remounts, the rest of A and its momentum do nothing', async () => {
    const tracker = createStrokeTracker(noTimers);
    const old = fakeTarget({ id: 'sync' });
    const unregister = tracker.register(old.target);
    tracker.phase({ t: -1, phase: 'began', momentum: 'none' });
    for (let i = 0; i < 4; i++) tracker.wheel(wheel(i * 16, 10));
    expect(old.steps()).toEqual(['step 1']);
    // The step remounts the page: the new instance registers, the old one leaves, the step settles.
    const fresh = fakeTarget({ id: 'sync' });
    tracker.register(fresh.target);
    unregister();
    await old.settle();
    for (let i = 4; i < 40; i++) tracker.wheel(wheel(i * 16, Math.max(1, 10 - i / 4)));
    expect(fresh.steps()).toEqual([]);
    expect(fresh.log.filter((l) => l.startsWith('follow'))).toEqual([]);
  });

  for (const gap of [50, 150, 220]) {
    it(`stroke B begins ${gap} ms after A: exactly one more step, to the new target`, async () => {
      const tracker = createStrokeTracker(noTimers);
      const old = fakeTarget({ id: 'sync' });
      const unregister = tracker.register(old.target);
      stroke(tracker, 0, 8, 15); // ends at 128
      expect(old.steps()).toEqual(['step 1']);
      const fresh = fakeTarget({ id: 'sync' });
      tracker.register(fresh.target);
      unregister();
      // B arrives while A's step is still settling, then A settles.
      stroke(tracker, 128 + gap, 8, 15);
      await old.settle();
      expect(fresh.steps()).toEqual(['step 1']);
      await fresh.settle();
      expect(fresh.steps()).toEqual(['step 1']);
      expect(old.steps()).toEqual(['step 1']);
    });

    it(`stroke B ${gap} ms after A, once A has settled: one step, no repeat`, async () => {
      const tracker = createStrokeTracker(noTimers);
      const t = fakeTarget({ id: 'sync' });
      tracker.register(t.target);
      stroke(tracker, 0, 8, 15);
      await t.settle();
      stroke(tracker, 128 + gap, 8, 15);
      expect(t.steps()).toEqual(['step 1', 'step 1']);
    });
  }

  it('a step queued during the settle goes to whichever target is registered when it ends', async () => {
    const tracker = createStrokeTracker(noTimers);
    const first = fakeTarget({ id: 'sync' });
    const unregister = tracker.register(first.target);
    stroke(tracker, 0, 8, 15);
    stroke(tracker, 200, 8, 15); // B, queued while A settles
    expect(first.steps()).toEqual(['step 1']);
    const second = fakeTarget({ id: 'sync' });
    unregister();
    tracker.register(second.target);
    await first.settle();
    expect(second.steps()).toEqual(['step 1']);
    expect(first.steps()).toEqual(['step 1']);
  });

  it('a queued step is dropped when the next page has no neighbour that way', async () => {
    const tracker = createStrokeTracker(noTimers);
    const first = fakeTarget({ id: 'sync' });
    const unregister = tracker.register(first.target);
    stroke(tracker, 0, 8, 15);
    stroke(tracker, 200, 8, 15);
    const last = fakeTarget({ id: 'sync', next: false });
    unregister();
    tracker.register(last.target);
    await first.settle();
    expect(last.steps()).toEqual([]);
  });

  it('a step waits for the new page to finish entering', async () => {
    const tracker = createStrokeTracker(noTimers);
    let entered!: () => void;
    const first = fakeTarget({ id: 'sync' });
    const unregister = tracker.register(first.target);
    stroke(tracker, 0, 8, 15);
    stroke(tracker, 200, 8, 15);
    const second = fakeTarget({ id: 'sync' });
    second.target.whenIdle = () => new Promise<void>((done) => (entered = done));
    unregister();
    tracker.register(second.target);
    await first.settle();
    expect(second.steps()).toEqual([]);
    entered();
    await flush();
    expect(second.steps()).toEqual(['step 1']);
  });

  it('a step queued during the settle waits for the remounted page, which registers after the old one left', async () => {
    const tracker = createStrokeTracker(noTimers);
    const a = fakeTarget({ id: 'sync-tabs' });
    const unregister = tracker.register(a.target);
    stroke(tracker, 0, 8, 15);
    stroke(tracker, 200, 8, 15); // B's stroke, queued while A settles
    // The old page settles and leaves; nothing is registered yet.
    unregister();
    await a.settle();
    expect(a.steps()).toEqual(['step 1']);
    // The remounted page registers; the step reaches it.
    const b = fakeTarget({ id: 'sync-tabs' });
    tracker.register(b.target);
    await flush();
    expect(b.steps()).toEqual(['step 1']);
  });

  it('waits on one deadline timer, not by polling', async () => {
    const timers: (() => void)[] = [];
    const cleared: unknown[] = [];
    const tracker = createStrokeTracker({
      setTimer: (fn) => timers.push(fn),
      clearTimer: (id) => cleared.push(id),
    });
    const a = fakeTarget({ id: 'sync-tabs' });
    const unregister = tracker.register(a.target);
    stroke(tracker, 0, 8, 15);
    unregister();
    const before = timers.length;
    await a.settle();
    await flush();
    expect(timers.length).toBe(before + 1); // the deadline, once
    tracker.register(fakeTarget({ id: 'sync-tabs' }).target);
    expect(cleared.length).toBeGreaterThan(0); // registering cancels it
  });

  it('gives up on a page that never comes back, and a later stroke still works', async () => {
    const timers: (() => void)[] = [];
    const tracker = createStrokeTracker({
      setTimer: (fn) => timers.push(fn),
      clearTimer: () => {},
    });
    const a = fakeTarget({ id: 'sync-tabs' });
    const unregister = tracker.register(a.target);
    stroke(tracker, 0, 8, 15);
    unregister();
    await a.settle();
    timers.at(-1)?.(); // the deadline
    await flush();
    const later = fakeTarget({ id: 'sync-tabs' });
    tracker.register(later.target);
    stroke(tracker, 5000, 8, 15);
    expect(later.steps()).toEqual(['step 1']);
  });

  it('a page with a different id does not take the step', async () => {
    const tracker = createStrokeTracker(noTimers);
    const a = fakeTarget({ id: 'sync-tabs' });
    const unregister = tracker.register(a.target);
    stroke(tracker, 0, 8, 15);
    stroke(tracker, 200, 8, 15);
    unregister();
    await a.settle();
    const other = fakeTarget({ id: 'settings' });
    tracker.register(other.target);
    await flush();
    expect(other.steps()).toEqual([]);
  });
});

describe('stroke tracker: stroke B begins while the page is between two instances', () => {
  /** A stroke whose events land on `element`. */
  function strokeOn(tracker: ReturnType<typeof createStrokeTracker>, element: unknown, t0: number) {
    tracker.phase({ t: t0 - 1, phase: 'began', momentum: 'none' });
    for (let i = 0; i < 8; i++) tracker.wheel({ ...wheel(t0 + i * 16, 15), element });
    tracker.phase({ t: t0 + 128, phase: 'ended', momentum: 'none' });
  }

  for (const [name, element] of [
    ['an element owned by nothing', { loose: true }],
    ['an element inside the old, now unregistered, page', { inOldPage: true }],
  ] as const) {
    it(`B on ${name}: queued, and delivered to the new page once it registers`, async () => {
      const tracker = createStrokeTracker(noTimers);
      const old = fakeTarget({ id: 'sync-tabs' });
      const unregister = tracker.register(old.target);
      strokeOn(tracker, {}, 0); // A commits
      expect(old.steps()).toEqual(['step 1']);
      unregister(); // the old page is gone, the new one has not registered yet
      strokeOn(tracker, element, 200); // B
      await old.settle();
      const fresh = fakeTarget({ id: 'sync-tabs' });
      tracker.register(fresh.target);
      await flush();
      expect(fresh.steps()).toEqual(['step 1']);
      expect(old.steps()).toEqual(['step 1']);
    });
  }

  it('a fresh stroke cannot change which page the step waits for', async () => {
    const tracker = createStrokeTracker(noTimers);
    const old = fakeTarget({ id: 'sync-tabs' });
    const unregister = tracker.register(old.target);
    strokeOn(tracker, {}, 0);
    unregister();
    await old.settle();
    // Nothing is registered; a stroke with no owner arrives while the step waits.
    strokeOn(tracker, { loose: true }, 300);
    const fresh = fakeTarget({ id: 'sync-tabs' });
    tracker.register(fresh.target);
    await flush();
    expect(fresh.steps()).toEqual(['step 1']);
  });

  it('without a remount (Todo) a stroke on the same page still queues and steps once', async () => {
    const tracker = createStrokeTracker(noTimers);
    const t = fakeTarget();
    tracker.register(t.target);
    strokeOn(tracker, {}, 0);
    strokeOn(tracker, {}, 200);
    expect(t.steps()).toEqual(['step 1']);
    await t.settle();
    expect(t.steps()).toEqual(['step 1', 'step 1']);
  });
});
