import { describe, expect, it } from 'vitest';
import type { Reflection } from '../../lib/ipc/bindings';
import { soFarStore } from './reflection-so-far.svelte';

const made = (verdict: string) => ({ verdict }) as Reflection;

describe('So far Reflections', () => {
  it('are kept per kind and period', () => {
    soFarStore.keep('week', '2026-12-14', made('A'), 1);
    soFarStore.keep('day', '2026-12-14', made('B'), 2);
    expect(soFarStore.get('week', '2026-12-14')?.reflection.verdict).toBe('A');
    expect(soFarStore.get('day', '2026-12-14')?.reflection.verdict).toBe('B');
    expect(soFarStore.get('day', '2026-12-15')).toBeUndefined();
  });

  it('are replaced by a refresh, with the time it was read', () => {
    soFarStore.keep('day', '2026-12-17', made('first'), 10);
    soFarStore.keep('day', '2026-12-17', made('second'), 20);
    expect(soFarStore.get('day', '2026-12-17')).toEqual({ reflection: made('second'), at: 20 });
  });
});
