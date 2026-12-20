import { describe, expect, it } from 'vitest';
import { pillBox, pillPullFor, tabKeyTarget } from './segment-bar';

const boxes = [
  { left: 0, width: 100 },
  { left: 100, width: 100 },
  { left: 200, width: 100 },
];
const centers = [50, 150, 250];

describe('pillPullFor', () => {
  it('moves the pill towards the next stop as the content goes left', () => {
    expect(pillPullFor(centers, 0, -180, 360)).toBeCloseTo(50);
    expect(pillPullFor(centers, 1, -360, 360)).toBeCloseTo(100);
  });

  it('moves it towards the previous stop as the content goes right', () => {
    expect(pillPullFor(centers, 2, 180, 360)).toBeCloseTo(-50);
    expect(pillPullFor(centers, 1, 360, 360)).toBeCloseTo(-100);
  });

  it('rests with no movement', () => {
    expect(pillPullFor(centers, 1, 0, 360)).toBe(0);
  });

  it('keeps pulling outward past an end, by one stop width at most per page', () => {
    expect(pillPullFor(centers, 0, 90, 360)).toBeCloseTo(-25);
    expect(pillPullFor(centers, 2, -90, 360)).toBeCloseTo(25);
  });
});

describe('pillBox', () => {
  it('rests under the current segment', () => {
    expect(pillBox(boxes, 1, null)).toEqual({ left: 100, width: 100 });
    expect(pillBox(boxes, 1, 0)).toEqual({ left: 100, width: 100 });
  });

  it('follows the finger between segments', () => {
    expect(pillBox(boxes, 1, 50)).toEqual({ left: 150, width: 100 });
  });

  it('squishes against the edge past the ends, by at most the overshoot', () => {
    const past = pillBox(boxes, 2, 1000);
    expect((past?.left ?? 0) + (past?.width ?? 0)).toBe(300);
    expect(past?.width).toBeLessThan(100);
    expect(past?.width).toBeGreaterThanOrEqual(76);
    const before = pillBox(boxes, 0, -1000);
    expect(before?.left).toBe(0);
    expect(before?.width).toBe(76);
  });

  it('is null with nothing measured', () => {
    expect(pillBox([], 0, null)).toBeNull();
  });
});

describe('tabKeyTarget', () => {
  it('moves focus without wrapping', () => {
    expect(tabKeyTarget(1, 'ArrowRight', 3)).toBe(2);
    expect(tabKeyTarget(2, 'ArrowRight', 3)).toBe(2);
    expect(tabKeyTarget(0, 'ArrowLeft', 3)).toBe(0);
    expect(tabKeyTarget(1, 'Home', 3)).toBe(0);
    expect(tabKeyTarget(1, 'End', 3)).toBe(2);
    expect(tabKeyTarget(1, 'a', 3)).toBeNull();
  });
});
