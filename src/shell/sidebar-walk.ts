/** What the walk needs of a nav entry. */
interface WalkEntry {
  id: string;
  manifest: { nav: { placement?: string } };
}

/**
 * The Modules in the order the sidebar draws them: the main group in nav order, then the bottom group
 * (Sync, Settings). Disabled Modules are not in `entries`, so they are skipped. The ⌥ Module switcher walks
 * this list.
 */
export function sidebarWalk<T extends WalkEntry>(entries: readonly T[]): T[] {
  const bottom = (e: T) => e.manifest.nav.placement === 'bottom';
  return [...entries.filter((e) => !bottom(e)), ...entries.filter(bottom)];
}
