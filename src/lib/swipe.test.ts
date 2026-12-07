import { describe, expect, it } from 'vitest';
import {
  createWheelStepper,
  lockAxis,
  ROW_COMMIT_PX,
  rowOffset,
  rowSwipeOutcome,
  sheetShouldClose,
  viewSwipeStep,
  WHEEL_QUIET_MS,
  WHEEL_STEP_PX,
  wheelAxis,
  wheelDeltas,
  wheelTarget,
} from './swipe';

const both = { right: true, left: true };

describe('lockAxis', () => {
  it('waits inside the dead zone', () => {
    expect(lockAxis(3, 3)).toBeNull();
  });
  it('locks sideways only when clearly sideways', () => {
    expect(lockAxis(20, 4)).toBe('x');
    expect(lockAxis(-20, 10)).toBe('x');
    expect(lockAxis(10, 10)).toBe('y');
    expect(lockAxis(4, 20)).toBe('y');
  });
});

describe('row swipes', () => {
  it('follows the finger up to the commit distance, then resists', () => {
    expect(rowOffset(40, both)).toBe(40);
    expect(rowOffset(ROW_COMMIT_PX, both)).toBe(ROW_COMMIT_PX);
    expect(rowOffset(ROW_COMMIT_PX + 100, both)).toBeLessThan(ROW_COMMIT_PX + 100);
    expect(rowOffset(-(ROW_COMMIT_PX + 100), both)).toBeLessThan(-ROW_COMMIT_PX);
  });
  it('does not move towards a side with no action', () => {
    expect(rowOffset(50, { right: false, left: true })).toBe(0);
    expect(rowOffset(-50, { right: true, left: false })).toBe(0);
  });
  it('commits right and left past the distance only', () => {
    expect(rowSwipeOutcome(ROW_COMMIT_PX, both)).toBe('right');
    expect(rowSwipeOutcome(-ROW_COMMIT_PX, both)).toBe('left');
    expect(rowSwipeOutcome(ROW_COMMIT_PX - 1, both)).toBeNull();
    expect(rowSwipeOutcome(200, { right: false, left: true })).toBeNull();
  });
});

describe('row flicks', () => {
  it('commits a fast short swipe both ways', () => {
    expect(rowSwipeOutcome(50, both, 60)).toBe('right');
    expect(rowSwipeOutcome(-50, both, 60)).toBe('left');
    expect(rowSwipeOutcome(350, both, 250)).toBe('right');
  });
  it('ignores a slow short one, a tiny one, and a side with no action', () => {
    expect(rowSwipeOutcome(50, both, 400)).toBeNull();
    expect(rowSwipeOutcome(20, both, 10)).toBeNull();
    expect(rowSwipeOutcome(-50, { right: true, left: false }, 60)).toBeNull();
  });
});

describe('viewSwipeStep', () => {
  it('goes to the next view on a left swipe and the previous on a right one', () => {
    expect(viewSwipeStep(-80, 5)).toBe(1);
    expect(viewSwipeStep(80, -5)).toBe(-1);
  });
  it('ignores short or slanted swipes', () => {
    expect(viewSwipeStep(-50, 0)).toBe(0);
    expect(viewSwipeStep(-90, 60)).toBe(0);
  });
});

describe('sheetShouldClose', () => {
  it('closes on a long pull or a quick flick', () => {
    expect(sheetShouldClose(120, 800)).toBe(true);
    expect(sheetShouldClose(60, 80)).toBe(true);
  });
  it('stays on a short slow pull', () => {
    expect(sheetShouldClose(60, 600)).toBe(false);
    expect(sheetShouldClose(10, 5)).toBe(false);
  });
});

describe('wheelDeltas', () => {
  it('takes deltaX as horizontal and deltaY as vertical', () => {
    expect(wheelDeltas({ deltaX: 12, deltaY: -3, shiftKey: false })).toEqual({ x: 12, y: -3 });
  });

  it('reads Shift+scroll reported as deltaY as horizontal', () => {
    expect(wheelDeltas({ deltaX: 0, deltaY: 40, shiftKey: true })).toEqual({ x: 40, y: 0 });
  });

  it('keeps a deltaX the browser already swapped for Shift', () => {
    expect(wheelDeltas({ deltaX: 40, deltaY: 0, shiftKey: true })).toEqual({ x: 40, y: 0 });
  });
});

describe('wheelAxis', () => {
  it('picks the larger delta and none for zero', () => {
    expect(wheelAxis({ x: 9, y: 2 })).toBe('x');
    expect(wheelAxis({ x: -1, y: 5 })).toBe('y');
    expect(wheelAxis({ x: 0, y: 0 })).toBeNull();
  });
});

describe('wheelTarget', () => {
  it('changes Module over the sidebar on either axis', () => {
    expect(wheelTarget('sidebar', 'x')).toBe('module');
    expect(wheelTarget('sidebar', 'y')).toBe('module');
  });

  it('leaves vertical scroll to a sidebar column that can scroll, but still switches Module sideways', () => {
    expect(wheelTarget('sidebar', 'y', true)).toBeNull();
    expect(wheelTarget('sidebar', 'x', true)).toBe('module');
    expect(wheelTarget('todo', 'x', true)).toBe('view');
  });

  it('changes view over Todo on a horizontal swipe only', () => {
    expect(wheelTarget('todo', 'x')).toBe('view');
    expect(wheelTarget('todo', 'y')).toBeNull();
  });

  it('does nothing elsewhere or without an axis', () => {
    expect(wheelTarget('other', 'x')).toBeNull();
    expect(wheelTarget('other', 'y')).toBeNull();
    expect(wheelTarget('sidebar', null)).toBeNull();
  });
});

describe('createWheelStepper', () => {
  const make = () => {
    let t = 1000;
    const stepper = createWheelStepper({
      threshold: WHEEL_STEP_PX,
      quietMs: WHEEL_QUIET_MS,
      now: () => t,
    });
    return {
      push: (d: number, after = 10) => {
        t += after;
        return stepper.push(d);
      },
      wait: (ms: number) => {
        t += ms;
      },
    };
  };

  it('stays quiet below the threshold', () => {
    const w = make();
    expect(w.push(20)).toBe(0);
    expect(w.push(20)).toBe(0);
  });

  it('steps once the gesture passes the threshold: positive is next, negative previous', () => {
    const a = make();
    expect(a.push(30)).toBe(0);
    expect(a.push(40)).toBe(1);
    const b = make();
    expect(b.push(-30)).toBe(0);
    expect(b.push(-40)).toBe(-1);
  });

  it('gives one step for a whole momentum tail', () => {
    const w = make();
    const steps = [80, 120, 90, 60, 30, 10, 4, 2].map((d) => w.push(d, 16));
    expect(steps.filter((s) => s !== 0)).toEqual([1]);
  });

  it('allows the next step after a quiet period', () => {
    const w = make();
    expect(w.push(100)).toBe(1);
    expect(w.push(100, WHEEL_QUIET_MS - 1)).toBe(0);
    w.wait(WHEEL_QUIET_MS);
    expect(w.push(100, 0)).toBe(1);
  });

  it('forgets a short nudge once the quiet period passes', () => {
    const w = make();
    expect(w.push(40)).toBe(0);
    w.wait(WHEEL_QUIET_MS);
    expect(w.push(40, 0)).toBe(0);
  });

  it('restarts the count when the direction flips before a step', () => {
    const w = make();
    expect(w.push(50)).toBe(0);
    expect(w.push(-50)).toBe(0);
    expect(w.push(-20)).toBe(-1);
  });
});
