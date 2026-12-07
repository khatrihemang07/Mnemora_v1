import { describe, expect, it } from 'vitest';
import { landsOnOpen } from './launcher.svelte';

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
