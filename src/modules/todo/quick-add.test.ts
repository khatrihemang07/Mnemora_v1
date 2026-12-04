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
