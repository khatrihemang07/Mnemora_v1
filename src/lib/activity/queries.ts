import { queryOptions } from '@tanstack/svelte-query';
import { type ActivityItem, commands } from '../ipc/bindings';
import { unwrap } from '../ipc/unwrap';

/** The most rows of one item's History a panel reads at once. */
export const HISTORY_ROWS = 200;

/** The time zone Rust cuts days in: this window's own. */
export const zoneOf = (): string => Intl.DateTimeFormat().resolvedOptions().timeZone;

/** What the filters offer (Modules, kinds, devices, sources); the kinds also give every row its label. */
export const optionsQuery = queryOptions({
  queryKey: ['activity', 'options'],
  queryFn: () => unwrap(commands.activityOptions()),
  staleTime: Number.POSITIVE_INFINITY,
});

/** One item's History: every row of it, newest first (a later slice gives it a command of its own). */
export const itemHistoryQuery = (item: ActivityItem) =>
  queryOptions({
    queryKey: ['activity', 'item', item],
    queryFn: () => unwrap(commands.activityPage({ item }, null, HISTORY_ROWS, zoneOf())),
    staleTime: Number.POSITIVE_INFINITY,
  });
