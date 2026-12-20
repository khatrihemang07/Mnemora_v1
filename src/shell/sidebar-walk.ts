/** What the walk needs of a nav entry. */
interface WalkEntry {
  id: string;
  manifest: { nav: { placement?: string } };
}

/**
 * The Modules in the order the sidebar draws them: the main group in nav order, then the bottom group
 * (Sync, Settings). Disabled Modules are not in `entries`, so they are skipped. Alt + scroll on the
 * Mac walks this list.
 */
export function sidebarWalk<T extends WalkEntry>(entries: readonly T[]): T[] {
  const bottom = (e: T) => e.manifest.nav.placement === 'bottom';
  return [...entries.filter((e) => !bottom(e)), ...entries.filter(bottom)];
}

/** The entry `step` away from `id` along the walk (1 below in the sidebar), or undefined at either end or for an unknown id. */
export function walkNeighbour<T extends WalkEntry>(
  walk: readonly T[],
  id: string | undefined,
  step: -1 | 1,
): T | undefined {
  const at = walk.findIndex((e) => e.id === id);
  return at === -1 ? undefined : walk[at + step];
}
