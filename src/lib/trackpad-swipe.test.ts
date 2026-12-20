import { describe, expect, it } from 'vitest';
import { createWheelPager, type WheelContext, type WheelSample } from './trackpad-swipe';

const ctx: WheelContext = { size: 600, hasPrev: true, hasNext: true };
const ev = (deltaX: number, t: number, extra: Partial<WheelSample> = {}): WheelSample => ({
  deltaX,
  deltaY: 0,
  shiftKey: false,
  t,
  ...extra,
});
const evY = (deltaY: number, t: number, extra: Partial<WheelSample> = {}): WheelSample => ({
  deltaX: 0,
  deltaY,
  shiftKey: false,
  altKey: true,
  t,
  ...extra,
});

/** Feeds `n` equal events 16 ms apart from `t0`; returns the last result. */
function drive(p: ReturnType<typeof createWheelPager>, n: number, dx: number, t0 = 0, c = ctx) {
  let r = p.feed(ev(dx, t0), c);
  for (let i = 1; i < n; i++) r = p.feed(ev(dx, t0 + i * 16), c);
  return r;
}

describe('sideways wheel pager', () => {
  it('follows the fingers 1:1: fingers left (positive deltaX, natural) move the page left', () => {
    const p = createWheelPager({ axis: 'x' });
    const r = drive(p, 5, 10);
    expect(r.claimed).toBe(true);
    expect(r.offset).toBe(-50);
  });

  it('flips deltaX back when natural scrolling is off, so it still follows the fingers', () => {
    const p = createWheelPager({ axis: 'x' });
    expect(p.feed(ev(-20, 0, { natural: false }), ctx).offset).toBe(-20);
    expect(createWheelPager({ axis: 'x' }).feed(ev(20, 0, { natural: false }), ctx).offset).toBe(
      20,
    );
  });

  it('leaves the first few px unclaimed until the axis is known', () => {
    const p = createWheelPager({ axis: 'x' });
    const r = p.feed(ev(3, 0), ctx);
    expect(r).toEqual({ claimed: false, offset: null, settle: null });
    expect(p.feed(ev(10, 16), ctx).claimed).toBe(true);
  });

  it('refuses a mostly vertical scroll for the whole gesture', () => {
    const p = createWheelPager({ axis: 'x' });
    expect(p.feed({ ...ev(2, 0), deltaY: 40 }, ctx).claimed).toBe(false);
    for (let i = 1; i < 20; i++)
      expect(p.feed({ ...ev(30, i * 16), deltaY: 0 }, ctx).claimed).toBe(false);
    expect(p.phase).toBe('refused');
  });

  it('ignores Shift and Alt scrolling and a Ctrl pinch', () => {
    for (const extra of [{ shiftKey: true }, { altKey: true }, { ctrlKey: true }]) {
      const p = createWheelPager({ axis: 'x' });
      expect(p.feed(ev(50, 0, extra), ctx).claimed).toBe(false);
    }
  });

  it('commits to the next item past a third of the size when the wheel goes quiet', () => {
    const p = createWheelPager({ axis: 'x' });
    drive(p, 30, 8); // 240 px at a slow 0.5 px/ms
    expect(p.release(ctx)).toBe(1);
  });

  it('commits to the previous item for fingers moving right', () => {
    const p = createWheelPager({ axis: 'x' });
    drive(p, 30, -8);
    expect(p.release(ctx)).toBe(-1);
  });

  it('springs back a short, slow drag', () => {
    const p = createWheelPager({ axis: 'x' });
    drive(p, 10, 3); // 30 px at 0.19 px/ms
    expect(p.release(ctx)).toBe(0);
  });

  it('commits a short flick', () => {
    const p = createWheelPager({ axis: 'x' });
    drive(p, 4, 20); // 80 px at 1.25 px/ms
    expect(p.release(ctx)).toBe(1);
  });

  it('rubber-bands where there is no neighbour and never commits there', () => {
    const p = createWheelPager({ axis: 'x' });
    const c = { ...ctx, hasNext: false };
    const r = drive(p, 30, 8, 0, c);
    expect(r.offset).toBeCloseTo(-240 * 0.55);
    expect(p.release(c)).toBe(0);
  });

  it('stops following at one page', () => {
    const p = createWheelPager({ axis: 'x' });
    expect(drive(p, 100, 20).offset).toBe(-600);
  });

  it('returns past zero to the other side when the fingers reverse', () => {
    const p = createWheelPager({ axis: 'x' });
    drive(p, 5, 10);
    const r = drive(p, 10, -10, 100);
    expect(r.offset).toBe(50);
  });

  it('settles on its own when the momentum tail begins, and ignores the rest of the gesture', () => {
    const p = createWheelPager({ axis: 'x' });
    let t = 0;
    for (const d of [40, 50, 50, 40]) {
      t += 16;
      p.feed(ev(d, t), ctx);
    }
    let settle: number | null = null;
    for (const d of [30, 22, 16, 11, 8, 5, 3]) {
      t += 16;
      const r = p.feed(ev(d, t), ctx);
      if (r.settle !== null) settle = r.settle;
    }
    expect(settle).toBe(1);
    // The remaining momentum is claimed (nothing scrolls) but moves nothing and ends nothing.
    t += 16;
    const after = p.feed(ev(2, t), ctx);
    expect(after).toEqual({ claimed: true, offset: null, settle: null });
    expect(p.release(ctx)).toBeNull();
  });

  it('does not mistake a steady slow drag for a tail', () => {
    const p = createWheelPager({ axis: 'x' });
    for (let i = 0; i < 30; i++) expect(p.feed(ev(2, i * 16), ctx).settle).toBeNull();
  });

  it('is one step per gesture: a new gesture needs a quiet gap', () => {
    const p = createWheelPager({ axis: 'x', quietMs: 100 });
    drive(p, 30, 8);
    expect(p.release(ctx)).toBe(1);
    expect(p.feed(ev(8, 500), ctx).claimed).toBe(true);
    expect(p.feed(ev(8, 516), ctx).offset).toBe(null);
    // Quiet for longer than quietMs: fresh.
    const r = drive(p, 5, 10, 900);
    expect(r.offset).toBe(-50);
  });

  it('hold() keeps the events of a finished gesture from starting a new one', () => {
    const p = createWheelPager({ axis: 'x', quietMs: 100 });
    p.hold(1000);
    expect(p.feed(ev(30, 1050), ctx)).toEqual({ claimed: true, offset: null, settle: null });
    expect(p.feed(ev(30, 1200), ctx).claimed).toBe(true);
    expect(p.feed(ev(30, 1216), ctx).claimed).toBe(true);
    expect(p.phase).toBe('dragging');
  });

  it('counts a notched wheel in lines as 16 px each', () => {
    const p = createWheelPager({ axis: 'x' });
    expect(p.feed(ev(1, 0, { deltaMode: 1 }), ctx).offset).toBe(-16);
  });

  it('keeps claiming after Alt is released mid-gesture of the y swipe (momentum)', () => {
    const p = createWheelPager({ axis: 'y' });
    p.feed(evY(10, 0), ctx);
    expect(p.feed(evY(10, 16, { altKey: false }), ctx).claimed).toBe(true);
  });
});

describe('vertical (Alt) wheel pager', () => {
  it('needs Alt held to start', () => {
    const p = createWheelPager({ axis: 'y' });
    expect(p.feed(evY(40, 0, { altKey: false }), ctx).claimed).toBe(false);
  });

  it('scrolling down moves the page up, towards the next item, whatever the natural setting', () => {
    for (const natural of [true, false]) {
      const p = createWheelPager({ axis: 'y' });
      const r = p.feed(evY(30, 0, { natural }), ctx);
      expect(r.offset).toBe(-30);
    }
  });

  it('commits at a third of the height', () => {
    const p = createWheelPager({ axis: 'y' });
    const c = { size: 600, hasPrev: true, hasNext: true };
    for (let i = 0; i < 30; i++) p.feed(evY(8, i * 16), c);
    expect(p.release(c)).toBe(1);
  });

  it('ignores a mostly sideways Alt scroll', () => {
    const p = createWheelPager({ axis: 'y' });
    expect(p.feed({ ...evY(2, 0), deltaX: 40 }, ctx).claimed).toBe(false);
    expect(p.phase).toBe('refused');
  });
});
