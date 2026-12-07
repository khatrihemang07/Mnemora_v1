import { describe, expect, it } from 'vitest';
import {
  lockAxis,
  sheetShouldClose,
  viewSwipeStep,
} from './swipe';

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
