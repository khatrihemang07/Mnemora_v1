import { describe, expect, it } from 'vitest';
import { pillBox, settleIndex, tabKeyTarget } from './segment-bar';

const boxes = [
  { left: 0, width: 100 },
  { left: 100, width: 100 },
  { left: 200, width: 100 },
];
const centers = [50, 150, 250];

describe('settleIndex', () => {
  const settle = (from: number, dx: number, velocity = 0) =>
    settleIndex({ from, dx, velocity, centers, stepPx: 100 });

  it('lands on the segment nearest the pill', () => {
    expect(settle(0, 100)).toBe(1);
    expect(settle(0, 210)).toBe(2);
    expect(settle(2, -100)).toBe(1);
  });

  it('stays when the drag is short and slow', () => {
    expect(settle(1, 20)).toBe(1);
    expect(settle(1, -20)).toBe(1);
  });

  it('moves one on a third of a segment even when still nearest the start', () => {
    expect(settle(0, 40)).toBe(1);
    expect(settle(2, -40)).toBe(1);
  });

  it('moves one on a flick', () => {
    expect(settle(1, 31, 0.5)).toBe(2);
    expect(settle(1, -31, -0.5)).toBe(0);
  });

  it('never goes past the first or last segment', () => {
    expect(settle(0, -80)).toBe(0);
    expect(settle(0, -31, -0.5)).toBe(0);
    expect(settle(2, 80)).toBe(2);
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
