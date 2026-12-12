import { describe, expect, it } from 'vitest';
import { menuOriginX, menuPlacement } from './phone-menu';

describe('menuPlacement (the menu opens on the side with room and never runs off the screen)', () => {
  const screen = { safeTop: 32, viewBottom: 545 };

  it('opens above when there is room for a few rows, using all of it', () => {
    expect(menuPlacement({ ...screen, top: 360, bottom: 505 })).toEqual({
      side: 'top',
      maxHeight: 316,
    });
  });
  it('hangs below a chip near the top of the screen', () => {
    expect(menuPlacement({ ...screen, top: 140, bottom: 170 })).toEqual({
      side: 'bottom',
      maxHeight: 363,
    });
  });
  it('stays above when that is still the roomier side', () => {
    expect(menuPlacement({ ...screen, top: 200, bottom: 500 })).toEqual({
      side: 'top',
      maxHeight: 156,
    });
  });
  it('keeps room for a couple of rows when there is hardly any', () => {
    expect(menuPlacement({ safeTop: 32, viewBottom: 120, top: 60, bottom: 90 }).maxHeight).toBe(96);
  });
});

describe('menuOriginX (the unroll grows from where the tapped chip really is)', () => {
  it('is the anchor centre measured from the menu left edge', () => {
    expect(menuOriginX(270, 164, 208)).toBe(106);
  });
  it('stays on the menu when the screen edge pushed the menu away from the anchor', () => {
    expect(menuOriginX(4, 8, 208)).toBe(0);
    expect(menuOriginX(390, 100, 208)).toBe(208);
  });
});
