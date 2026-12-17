import { describe, expect, it, vi } from 'vitest';
import { quickAddRequests } from './quick-add-request.svelte';

describe('opening Quick add from another Module', () => {
  it('says no when no host is mounted, and hands a request over once when one is', () => {
    const onadded = vi.fn();
    const request = { text: 'Call the dentist', source: 'next:reflection/day/2026-12-16', onadded };
    quickAddRequests.hosted = false;
    expect(quickAddRequests.open(request)).toBe(false);
    expect(quickAddRequests.take()).toBeNull();

    quickAddRequests.hosted = true;
    expect(quickAddRequests.open(request)).toBe(true);
    expect(quickAddRequests.take()).toBe(request);
    expect(quickAddRequests.take()).toBeNull();
    quickAddRequests.hosted = false;
  });
});
