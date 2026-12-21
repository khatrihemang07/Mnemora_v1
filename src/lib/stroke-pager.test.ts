import { describe, expect, it } from 'vitest';
import { initialStroke, type StrokeInput, type StrokeState, strokeReduce } from './stroke';
import { claimEntrance, type Entrance, inherit } from './stroke-pager';

const owed: Entrance = { key: 'tabs:log', axis: 'x', from: 300, at: 1000 };

describe('claimEntrance', () => {
  it('goes to the remount that shows the step’s destination', () => {
    expect(claimEntrance(owed, { key: 'tabs:log', axis: 'x' }, 1200)).toBe(owed);
  });
  it('is not played by a same-id mount of another destination', () => {
    expect(claimEntrance(owed, { key: 'tabs:devices', axis: 'x' }, 1200)).toBeNull();
  });
  it('is not played on another axis', () => {
    expect(claimEntrance(owed, { key: 'tabs:log', axis: 'y' }, 1200)).toBeNull();
  });
  it('lapses after 1500 ms', () => {
    expect(claimEntrance(owed, { key: 'tabs:log', axis: 'x' }, 2500)).toBeNull();
  });
  it('is nothing when nothing is owed', () => {
    expect(claimEntrance(null, { key: 'tabs:log', axis: 'x' }, 1200)).toBeNull();
  });
});

describe('a stroke in flight across a remount (Sync tabs: a step remounts the page)', () => {
  const wheel = (t: number, delta: number): StrokeInput => ({ kind: 'wheel', t, delta });

  /** Feeds events 16 ms apart from `t0`; returns the final state and the commits. */
  function stream(from: StrokeState, n: number, t0: number, delta: number) {
    let state = from;
    const commits: number[] = [];
    for (let i = 0; i < n; i++) {
      const r = strokeReduce(state, wheel(t0 + i * 16, delta));
      state = r.state;
      if (r.commit !== 0) commits.push(r.commit);
    }
    return { state, commits };
  }

  it('a stroke that stepped does not step again when the remounted page continues it', () => {
    const first = stream(initialStroke(), 3, 0, 10); // commits at its second event
    expect(first.commits).toEqual([1]);
    // The step remounts the page ~150 ms in; the new instance inherits the stroke...
    const kept = inherit({ stroke: first.state, queued: 0 }, 150);
    expect(kept).not.toBeNull();
    // ...and the rest of the same stroke (30 events in all, momentum included) does nothing.
    const rest = stream(kept?.stroke ?? initialStroke(), 27, 48, 10);
    expect(rest.commits).toEqual([]);
  });

  it('without the hand-over the remounted page would step a second time', () => {
    const first = stream(initialStroke(), 3, 0, 10);
    const rest = stream(initialStroke(), 27, 48, 10);
    expect(first.commits.length + rest.commits.length).toBe(2);
  });

  it('a genuinely new stroke after a gap still commits', () => {
    const first = stream(initialStroke(), 3, 0, 10);
    const kept = inherit({ stroke: first.state, queued: 0 }, 150);
    const next = stream(kept?.stroke ?? initialStroke(), 3, 400, 10);
    expect(next.commits).toEqual([1]);
  });

  it('is not inherited once the stroke is long over', () => {
    const first = stream(initialStroke(), 3, 0, 10);
    expect(inherit({ stroke: first.state, queued: 0 }, 1000)).toBeNull();
    expect(inherit(undefined, 0)).toBeNull();
  });

  it('a step a fresh stroke queued survives the remount however long ago its last event was', () => {
    const stale = stream(initialStroke(), 3, 0, 10).state;
    expect(inherit({ stroke: stale, queued: 1 }, 900)?.queued).toBe(1);
    expect(inherit({ stroke: stale, queued: 0 }, 900)).toBeNull();
  });

  it('but not for ever', () => {
    const stale = stream(initialStroke(), 3, 0, 10).state;
    expect(inherit({ stroke: stale, queued: 1 }, 60_000)).toBeNull();
  });
});
