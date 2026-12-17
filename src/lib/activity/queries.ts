import { infiniteQueryOptions, queryOptions } from '@tanstack/svelte-query';
import {
  type ActivityRowView,
  type ActivityTimeline,
  commands,
  type ItemRef,
  type RecordRef,
  type UndoneRecord,
} from '../ipc/bindings';
import { unwrap } from '../ipc/unwrap';
import { recordKey } from './undo';

/** The most rows of one item's History a panel reads at once (Rust's own cap). */
export const HISTORY_ROWS = 200;

/** Rows of an item's History a panel reads per page; "Show earlier" reads the next. */
export const HISTORY_PAGE = 50;

/** The time zone Rust cuts days in: this window's own. */
export const zoneOf = (): string => Intl.DateTimeFormat().resolvedOptions().timeZone;

/** What the filters offer (Modules, kinds, devices); the kinds also give every row its label. */
export const optionsQuery = queryOptions({
  queryKey: ['activity', 'options'],
  queryFn: () => unwrap(commands.activityOptions()),
  staleTime: Number.POSITIVE_INFINITY,
});

/** One item's History, newest first, a page at a time: `next` pages back to the item's first row. */
export const itemHistoryQuery = (item: ItemRef) =>
  infiniteQueryOptions({
    queryKey: ['activity', 'item', item],
    initialPageParam: null as string | null,
    queryFn: ({ pageParam }) =>
      unwrap(commands.activityItem(item, pageParam, HISTORY_PAGE, zoneOf())),
    getNextPageParam: (last: ActivityTimeline) => last.next ?? undefined,
    staleTime: Number.POSITIVE_INFINITY,
  });

/** Every row of the pages read so far, newest first. */
export const historyRows = (pages: ActivityTimeline[] | undefined): ActivityRowView[] =>
  pages?.flatMap((p) => p.days.flatMap((d) => d.rows)) ?? [];

/**
 * Which of `records` have been undone, and by which Undo (so Redo can undo that in turn), read from
 * the change log: true after a reload and on another device. Every Undo refreshes `['activity']`.
 */
export const undoneQuery = (records: readonly RecordRef[]) =>
  queryOptions({
    queryKey: ['activity', 'undone', records.map(recordKey)],
    queryFn: () => unwrap(commands.activityUndone([...records])),
    enabled: records.length > 0,
  });

/** The undone records by key, for a lookup. */
export const undoneByKey = (found: readonly UndoneRecord[] | undefined): Map<string, RecordRef> =>
  new Map((found ?? []).map((u) => [recordKey(u.record), u.by]));
