import { afterEach, describe, expect, it } from 'vitest';
import { launcher, requestFocusComposer, requestWriteToday } from './launcher.svelte';

afterEach(() => {
  launcher.pending = null;
});

describe('launcher requests', () => {
  it('focus-composer is its own request, so the feed is not asked to move', () => {
    requestFocusComposer();
    expect(launcher.pending).toBe('focus-composer');
  });

  it('write-today still lands on Today', () => {
    requestWriteToday();
    expect(launcher.pending).toBe('write-today');
  });
});
