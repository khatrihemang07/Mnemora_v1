import { describe, expect, it } from 'vitest';
import { menuMaxHeight } from './phone-menu';

describe('menuMaxHeight (the menu always fits above what it hangs from, so it never flips under the keyboard)', () => {
  it('is the room between the status bar and the top of the anchor, less the gaps', () => {
    expect(menuMaxHeight(360, 32)).toBe(316);
  });
  it('keeps room for a couple of rows when there is hardly any', () => {
    expect(menuMaxHeight(60, 32)).toBe(96);
  });
});
