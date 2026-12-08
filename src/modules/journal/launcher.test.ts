import { afterEach, describe, expect, it } from 'vitest';
import { launcher, requestCompose, requestFocusComposer } from './launcher.svelte';

afterEach(() => {
  launcher.pending = null;
});

describe('launcher requests', () => {
  it('focus-composer is its own request, so the feed is not asked to move', () => {
    requestFocusComposer();
    expect(launcher.pending).toBe('focus-composer');
  });

  it('compose still lands on Today', () => {
    requestCompose();
    expect(launcher.pending).toBe('compose');
  });
});
