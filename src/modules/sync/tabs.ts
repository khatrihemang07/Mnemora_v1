import type { RoutePath } from '../../lib/router';

export type SyncTab = 'devices' | 'conflicts' | 'log';

/** Sync's pages, in order. Each has its own address (B6b), so a link lands on a tab and Back returns to the last one. */
export const SYNC_TABS: { value: SyncTab; label: string; path: RoutePath }[] = [
  { value: 'devices', label: 'Devices', path: '/sync' },
  { value: 'conflicts', label: 'Conflicts', path: '/sync/conflicts' },
  { value: 'log', label: 'Sync log', path: '/sync/log' },
];

/** The tab an address belongs to; anything under `/sync` that is not a known page is Devices. */
export function tabForPath(pathname: string): SyncTab {
  // Compare (`/sync/conflicts/‹id›`) belongs to Conflicts.
  if (pathname.startsWith('/sync/conflicts/')) return 'conflicts';
  return SYNC_TABS.find((t) => t.path === pathname)?.value ?? 'devices';
}

/** The address of a tab. */
export function pathForTab(tab: SyncTab): RoutePath {
  return SYNC_TABS.find((t) => t.value === tab)?.path ?? '/sync';
}

/** The tabs with the Conflicts count (what Needs you) as the pill on Conflicts: "Conflicts 2". */
export function tabsWithCounts(
  conflicts: number,
): { value: SyncTab; label: string; path: RoutePath; count?: number }[] {
  return SYNC_TABS.map((t) => (t.value === 'conflicts' ? { ...t, count: conflicts } : t));
}

/** The tab one step along the strip (`1` to the right), or null at either end. */
export function neighbourTab(tab: SyncTab, step: -1 | 1): SyncTab | null {
  const at = SYNC_TABS.findIndex((t) => t.value === tab);
  return SYNC_TABS[at + step]?.value ?? null;
}
