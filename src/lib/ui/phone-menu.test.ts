import { describe, expect, it } from 'vitest';
import { menuMaxHeight, menuOriginX } from './phone-menu';

describe('menuMaxHeight (the menu always fits above what it hangs from, so it never flips under the keyboard)', () => {
  it('is the room between the status bar and the top of the anchor, less the gaps', () => {
    expect(menuMaxHeight(360, 32)).toBe(316);
  });
  it('keeps room for a couple of rows when there is hardly any', () => {
    expect(menuMaxHeight(60, 32)).toBe(96);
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
