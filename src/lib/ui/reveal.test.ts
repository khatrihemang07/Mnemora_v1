import { describe, expect, it } from 'vitest';
import { nearestDelta } from './reveal';

const view = { top: 100, bottom: 500 };

describe('nearestDelta', () => {
  it('does not move for a box in view', () => {
    expect(nearestDelta({ top: 150, bottom: 300 }, view)).toBe(0);
  });
  it('moves down just enough for a box below the fold', () => {
    expect(nearestDelta({ top: 450, bottom: 560 }, view)).toBe(60);
  });
  it('moves up for a box above the view', () => {
    expect(nearestDelta({ top: 60, bottom: 160 }, view)).toBe(-40);
  });
  it('lines up the top of a box taller than the view', () => {
    expect(nearestDelta({ top: 300, bottom: 900 }, view)).toBe(200);
  });
});
