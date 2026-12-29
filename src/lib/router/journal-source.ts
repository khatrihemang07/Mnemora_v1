/**
 * What the shell gives the Journal: the contribution of the Modules that are on (today Todo's
 * Comments) and the shell's navigation. A getter, so it follows the Modules that are switched on.
 */
import { getContext, setContext } from 'svelte';
import type { JournalCommentsContribution, RoutePath } from './manifest';

export interface JournalSource {
  /** The on Module's Comments, or null when none is on. */
  readonly comments: JournalCommentsContribution | null;
  navigate: (path: RoutePath) => void;
}

const KEY = Symbol('journal-source');

/** Called by the shell's component tree, during setup. */
export function provideJournalSource(source: JournalSource): void {
  setContext(KEY, source);
}

/** Read by the Journal; undefined when the shell has not provided one (a test or a bare render). */
export function useJournalSource(): JournalSource | undefined {
  return getContext<JournalSource | undefined>(KEY);
}
