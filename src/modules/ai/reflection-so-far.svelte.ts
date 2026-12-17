import { SvelteMap } from 'svelte/reactivity';
import type { Reflection, ReflectionKind } from '../../lib/ipc/bindings';

/** A So far Reflection and when it was read. */
export interface SoFar {
  reflection: Reflection;
  /** Milliseconds, for "as of 14:20". */
  at: number;
}

/**
 * So far Reflections of the current, unfinished periods, kept for the app session only: never
 * stored and never synced, so they are gone when the app closes. Reactive, so the page shows a
 * refresh at once.
 */
class SoFarStore {
  readonly #kept = new SvelteMap<string, SoFar>();

  get(kind: ReflectionKind, start: string): SoFar | undefined {
    return this.#kept.get(`${kind}:${start}`);
  }

  keep(kind: ReflectionKind, start: string, reflection: Reflection, at: number): void {
    this.#kept.set(`${kind}:${start}`, { reflection, at });
  }
}

export const soFarStore = new SoFarStore();
