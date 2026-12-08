import { afterEach, describe, expect, it } from 'vitest';
import { landsOnOpen, launcher, requestFocusComposer, requestWriteToday } from './launcher.svelte';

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

describe('landsOnOpen', () => {
  it('lands on Today the first time (nothing remembered)', () => {
    expect(landsOnOpen(false, false)).toBe(true);
  });

  it('leaves a return visit to the restore', () => {
    expect(landsOnOpen(true, false)).toBe(false);
  });

  it('lets an explicit request land even with a remembered position', () => {
    expect(landsOnOpen(true, true)).toBe(true);
  });
});
