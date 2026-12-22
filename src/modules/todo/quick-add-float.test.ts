import { describe, expect, it } from 'vitest';
import { floatingExpanded, floatingPlacement } from './quick-add-float';

describe('floatingExpanded', () => {
  const empty = { text: '', notesOpen: false, handTouched: false };

  it('is one row while empty', () => {
    expect(floatingExpanded(empty)).toBe(false);
  });

  it('shows the chips from the first character', () => {
    expect(floatingExpanded({ ...empty, text: 'a' })).toBe(true);
  });

  it('shows them once the + menu has set or opened something', () => {
    expect(floatingExpanded({ ...empty, notesOpen: true })).toBe(true);
    expect(floatingExpanded({ ...empty, handTouched: true })).toBe(true);
  });
});

describe('floatingPlacement', () => {
  const main = { left: 240, top: 50, width: 1676 };

  it('floats at the column’s left, just under the page title', () => {
    expect(floatingPlacement(main, { left: 700, bottom: 140, floor: 104 })).toEqual({
      left: 680,
      top: 156,
      width: 578,
    });
  });

  it('stays at the top of the list once the title has scrolled out', () => {
    expect(floatingPlacement(main, { left: 700, bottom: -300, floor: 104 }).top).toBe(112);
  });

  it('is centred near the top where the page has no big title', () => {
    expect(floatingPlacement(main, null)).toEqual({ left: 789, top: 122, width: 578 });
  });

  it('shrinks with a narrow window and stays inside it', () => {
    expect(floatingPlacement({ left: 60, top: 50, width: 500 }, null)).toMatchObject({
      left: 76,
      width: 468,
    });
    expect(floatingPlacement(main, { left: 1800, bottom: 140, floor: 104 }).left).toBe(1322);
  });
});
