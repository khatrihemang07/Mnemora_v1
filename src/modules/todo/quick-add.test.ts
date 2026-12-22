import { describe, expect, it } from 'vitest';

import { quickAdd } from './quick-add.svelte';

describe('Quick add marking', () => {
  it('marks the box opened outside Todo and by the phone long-press, not the other doors', () => {
    quickAdd.request(false);
    expect(quickAdd.tagged).toBe(true);
    quickAdd.close();
    expect(quickAdd.tagged).toBe(false);

    quickAdd.openFloating(null, null, true);
    expect(quickAdd.tagged).toBe(true);
    quickAdd.close();

    quickAdd.openFloating('2026-10-21');
    expect(quickAdd.floating).toBe(true);
    expect(quickAdd.tagged).toBe(false);
    quickAdd.close();

    quickAdd.request(true);
    expect(quickAdd.floating).toBe(true);
    expect(quickAdd.tagged).toBe(false);
    quickAdd.close();
  });
});

describe('Q inside Todo on Mac and web', () => {
  it('floats the card for the view’s place instead of opening the row at the list’s end', () => {
    quickAdd.viewPlace = () => ({ date: null, listId: 'groceries' });
    quickAdd.request(true);
    expect(quickAdd).toMatchObject({
      floating: true,
      listId: 'groceries',
      date: null,
      tagged: false,
    });
    quickAdd.close();
    quickAdd.viewPlace = null;
  });
});
