import { describe, expect, it } from 'vitest';
import { isSidewaysScroller, type ScrollBox, startsOnEditable } from './pager-guard';

const box = (over: Partial<ScrollBox> = {}): ScrollBox => ({
  overflowX: 'auto',
  overflowY: 'auto',
  scrollWidth: 100,
  clientWidth: 100,
  scrollHeight: 100,
  clientHeight: 100,
  pageScroller: false,
  explicitX: false,
  ...over,
});

describe('isSidewaysScroller', () => {
  it('ignores a vertical scroller whose overflow-x merely computed to auto', () => {
    expect(isSidewaysScroller(box({ scrollHeight: 900 }))).toBe(false);
    expect(isSidewaysScroller(box({ scrollHeight: 900, scrollWidth: 103 }))).toBe(false);
  });
  it('counts a box that scrolls both ways when it really overflows sideways', () => {
    expect(isSidewaysScroller(box({ scrollHeight: 900, scrollWidth: 300 }))).toBe(true);
  });
  it('ignores a page scroller even when something inside is wider', () => {
    expect(isSidewaysScroller(box({ scrollWidth: 300, pageScroller: true }))).toBe(false);
  });
  it('counts a code block or table that overflows sideways', () => {
    expect(isSidewaysScroller(box({ scrollWidth: 300 }))).toBe(true);
  });
  it('counts an explicit overflow-x-auto strip even if it also scrolls vertically', () => {
    expect(isSidewaysScroller(box({ scrollWidth: 300, scrollHeight: 900, explicitX: true }))).toBe(
      true,
    );
  });
  it('ignores content that fits', () => {
    expect(isSidewaysScroller(box({ explicitX: true }))).toBe(false);
  });
});

describe('startsOnEditable', () => {
  const fake = (hit: boolean) => ({ closest: () => (hit ? {} : null) }) as unknown as EventTarget;
  it('is true when the touch began in a text field', () => {
    expect(startsOnEditable(fake(true))).toBe(true);
  });
  it('is false elsewhere and for no target', () => {
    expect(startsOnEditable(fake(false))).toBe(false);
    expect(startsOnEditable(null)).toBe(false);
  });
});
