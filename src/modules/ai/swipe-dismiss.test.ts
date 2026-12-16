import { describe, expect, it } from 'vitest';
import { DISMISS_PX, dismissOnRelease, swipeOffset } from './swipe-dismiss';

describe('swiping a Next row away', () => {
  it('follows the finger sideways, up to the row’s width', () => {
    expect(swipeOffset(-30, 300)).toBe(-30);
    expect(swipeOffset(40, 300)).toBe(40);
    expect(swipeOffset(-500, 300)).toBe(-300);
  });

  it('dismisses past the threshold, either way, and springs back before it', () => {
    expect(dismissOnRelease(-DISMISS_PX)).toBe(true);
    expect(dismissOnRelease(DISMISS_PX + 1)).toBe(true);
    expect(dismissOnRelease(-(DISMISS_PX - 1))).toBe(false);
    expect(dismissOnRelease(0)).toBe(false);
  });
});
