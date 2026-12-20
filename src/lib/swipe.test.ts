import { describe, expect, it } from 'vitest';
import {
  createPagerGesture,
  lockAxis,
  PAGER_EDGE_PX,
  PAGER_FLICK_MIN_PX,
  pagerOffset,
  pagerRelease,
  releaseVelocity,
} from './swipe';

describe('lockAxis', () => {
  it('waits inside the dead zone', () => {
    expect(lockAxis(3, 3)).toBeNull();
  });
  it('locks sideways only when clearly sideways', () => {
    expect(lockAxis(20, 4)).toBe('x');
    expect(lockAxis(-20, 10)).toBe('x');
    expect(lockAxis(10, 10)).toBe('y');
    expect(lockAxis(11, 10)).toBe('x');
    expect(lockAxis(4, 20)).toBe('y');
  });
});

const W = 360;

describe('pagerOffset', () => {
  it('follows the finger one to one towards a neighbour', () => {
    expect(pagerOffset(-100, W, true, true)).toBe(-100);
    expect(pagerOffset(100, W, true, true)).toBe(100);
  });
  it('never moves further than one page', () => {
    expect(pagerOffset(-500, W, true, true)).toBe(-W);
  });
  it('rubber-bands at an end with no neighbour', () => {
    expect(pagerOffset(100, W, false, true)).toBeCloseTo(55);
    expect(pagerOffset(-100, W, true, false)).toBeCloseTo(-55);
    expect(pagerOffset(-100, W, false, true)).toBe(-100);
  });
});

describe('releaseVelocity', () => {
  it('is px per ms over the last 80ms only', () => {
    const samples = [
      { x: 0, t: 0 },
      { x: 10, t: 100 },
      { x: 50, t: 140 },
      { x: 90, t: 180 },
    ];
    expect(releaseVelocity(samples)).toBeCloseTo(1);
  });
  it('follows the finger after a reversal, never the old direction', () => {
    const samples = [
      { x: 0, t: 0 },
      { x: 200, t: 100 },
      { x: 175, t: 330 },
      { x: 150, t: 400 },
    ];
    expect(releaseVelocity(samples)).toBeLessThan(0);
  });
  it('is zero for one sample or no elapsed time', () => {
    expect(releaseVelocity([{ x: 0, t: 0 }])).toBe(0);
    expect(releaseVelocity([])).toBe(0);
    expect(
      releaseVelocity([
        { x: 0, t: 5 },
        { x: 9, t: 5 },
      ]),
    ).toBe(0);
  });
});

describe('pagerRelease', () => {
  const rel = (dx: number, v: number, hasPrev = true, hasNext = true) =>
    pagerRelease({ dx, velocity: v, width: W, hasPrev, hasNext });
  it('commits past a third of the width: left is next, right is previous', () => {
    expect(rel(-121, 0)).toBe(1);
    expect(rel(121, 0)).toBe(-1);
  });
  it('springs back short of a third', () => {
    expect(rel(-119, 0)).toBe(0);
  });
  it('commits on a flick of more than 30px', () => {
    expect(rel(-(PAGER_FLICK_MIN_PX + 1), -0.5)).toBe(1);
    expect(rel(PAGER_FLICK_MIN_PX + 1, 0.5)).toBe(-1);
  });
  it('ignores a fast tiny move and a slow short one', () => {
    expect(rel(-20, -1)).toBe(0);
    expect(rel(-60, -0.1)).toBe(0);
  });
  it('springs back on a flick against the drag', () => {
    expect(rel(-100, 0.6)).toBe(0);
  });
  it('stays at the ends', () => {
    expect(rel(200, 0, false, true)).toBe(0);
    expect(rel(-200, 0, true, false)).toBe(0);
    expect(rel(-50, -1, true, false)).toBe(0);
  });
});

describe('createPagerGesture', () => {
  const make = (hasPrev = true, hasNext = true) =>
    createPagerGesture({ width: W, hasPrev, hasNext });

  it('locks sideways, then follows the finger', () => {
    const g = make();
    g.down(200, 300, 0);
    expect(g.move(196, 300, 10)).toEqual({ phase: 'pending', offset: 0 });
    expect(g.move(150, 302, 20)).toEqual({ phase: 'locked', offset: -50 });
    expect(g.move(100, 302, 30)).toEqual({ phase: 'locked', offset: -100 });
  });

  it('hands a vertical start to the browser and stays out of it', () => {
    const g = make();
    g.down(200, 300, 0);
    expect(g.move(202, 280, 10).phase).toBe('vertical');
    expect(g.move(100, 280, 20).phase).toBe('vertical');
    expect(g.up(100, 280, 30)).toBe(0);
  });

  it('commits a long drag on release', () => {
    const g = make();
    g.down(300, 300, 0);
    g.move(250, 300, 100);
    g.move(150, 300, 200);
    expect(g.up(150, 300, 400)).toBe(1);
  });

  it('commits a quick flick', () => {
    const g = make();
    g.down(100, 300, 0);
    g.move(120, 300, 20);
    g.move(160, 300, 40);
    expect(g.up(160, 300, 50)).toBe(-1);
  });

  it('commits a quick stroke that eases off at the end (average speed counts)', () => {
    const g = make();
    // 37px in 100ms, decelerating: the last 80ms alone are slower than a flick.
    g.down(255, 300, 0);
    for (const [x, t] of [
      [245, 20],
      [234, 50],
      [227, 67],
      [222, 82],
    ] as const) {
      g.move(x, 300, t);
    }
    expect(g.up(218, 300, 100)).toBe(1);
  });

  it('commits a flick whose lift carries no further travel', () => {
    const g = make();
    g.down(300, 300, 0);
    g.move(270, 300, 40);
    expect(g.up(270, 300, 45)).toBe(1);
  });

  it('springs back a drag that is slow overall even with few samples', () => {
    const g = make();
    g.down(300, 300, 0);
    g.move(296, 300, 10);
    g.move(262, 300, 130);
    expect(g.up(262, 300, 135)).toBe(0);
  });

  it('springs back a slow short drag', () => {
    const g = make();
    g.down(100, 300, 0);
    g.move(130, 300, 100);
    g.move(160, 300, 300);
    expect(g.up(160, 300, 600)).toBe(0);
  });

  it('does not start within the edge band', () => {
    const g = make();
    g.down(PAGER_EDGE_PX - 1, 300, 0);
    expect(g.move(100, 300, 10).phase).toBe('idle');
    expect(g.up(200, 300, 20)).toBe(0);
    const h = make();
    h.down(W - PAGER_EDGE_PX + 1, 300, 0);
    expect(h.move(100, 300, 10).phase).toBe('idle');
  });

  it('forgets everything on cancel', () => {
    const g = make();
    g.down(300, 300, 0);
    g.move(150, 300, 10);
    g.cancel();
    expect(g.move(100, 300, 20).phase).toBe('idle');
    expect(g.up(100, 300, 30)).toBe(0);
  });

  it('rubber-bands at an end and does not commit', () => {
    const g = make(false, true);
    g.down(100, 300, 0);
    g.move(120, 300, 10);
    const r = g.move(200, 300, 20);
    expect(r.phase).toBe('locked');
    expect(r.offset).toBeCloseTo(55);
    expect(g.up(300, 300, 400)).toBe(0);
  });
});

describe('createPagerGesture on an inner surface (a view, a period, a month)', () => {
  const drag = (g: ReturnType<typeof createPagerGesture>, from: number, to: number, ms = 400) => {
    g.down(from, 300, 0);
    g.move(from + Math.sign(to - from) * 12, 300, 10);
    g.move(to, 300, ms - 10);
    return g.up(to, 300, ms);
  };

  it('declines a drag towards a side it does not claim, so the Module pager takes it', () => {
    const g = createPagerGesture({
      width: W,
      hasPrev: false,
      hasNext: true,
      claim: (step) => step === 1,
    });
    g.down(100, 300, 0);
    expect(g.move(130, 300, 10).phase).toBe('declined');
    expect(g.move(250, 300, 20).phase).toBe('declined');
    expect(g.up(250, 300, 30)).toBe(0);
  });

  it('claims a drag towards a side it does reach', () => {
    const g = createPagerGesture({
      width: W,
      hasPrev: false,
      hasNext: true,
      claim: (step) => step === 1,
    });
    g.down(300, 300, 0);
    expect(g.move(250, 300, 10).phase).toBe('locked');
  });

  it('decides the claim once, at the lock: a reversal afterwards rubber-bands, never hands over', () => {
    const g = createPagerGesture({
      width: W,
      hasPrev: false,
      hasNext: true,
      claim: (step) => step === 1,
    });
    g.down(200, 300, 0);
    g.move(150, 300, 10);
    const r = g.move(260, 300, 20);
    expect(r.phase).toBe('locked');
    expect(r.offset).toBeCloseTo(33);
  });

  it('can release towards a place that has no page to follow (the Lists sheet)', () => {
    const g = createPagerGesture({ width: W, hasPrev: true, hasNext: false, reachNext: true });
    g.down(300, 300, 0);
    const r = g.move(250, 300, 10);
    expect(r.offset).toBeCloseTo(-27.5);
    expect(g.move(100, 300, 200).offset).toBeCloseTo(-110);
    expect(g.up(100, 300, 400)).toBe(1);
  });

  it('does not use the screen edge band when asked not to (a calendar inside a sheet)', () => {
    const g = createPagerGesture({ width: W, hasPrev: true, hasNext: true, edge: false });
    expect(drag(g, 5, -200)).toBe(1);
  });
});
