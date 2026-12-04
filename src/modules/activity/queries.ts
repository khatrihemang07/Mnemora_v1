import { infiniteQueryOptions, queryOptions } from '@tanstack/svelte-query';
import { zoneOf } from '../../lib/activity/queries';
import { type ActivityQuery, type ActivityTimeline, commands } from '../../lib/ipc/bindings';
import { unwrap } from '../../lib/ipc/unwrap';
import { daysAround, daysOf } from './timeline';

/** Rows per page of the timeline: pages are loaded as the list is scrolled. */
export const ACTIVITY_PAGE = 50;

/** Today as `YYYY-MM-DD` in `zone`: the day the Home card's sentence is about. */
export function todayIn(zone: string, now: Date = new Date()): string {
  return new Intl.DateTimeFormat('en-CA', {
    timeZone: zone,
    year: 'numeric',
    month: '2-digit',
    day: '2-digit',
  }).format(now);
}

/** The Home card's sentence. Read again whenever Activity changes, and on a new day. */
export const summaryQuery = () => {
  const zone = zoneOf();
  const today = todayIn(zone);
  return queryOptions({
    queryKey: ['activity', 'summary', today],
    queryFn: () => unwrap(commands.activitySummary(zone, today)),
    staleTime: Number.POSITIVE_INFINITY,
  });
};

/**
 * The timeline for one question, newest first, a page at a time. It is a snapshot: new rows never
 * refresh it in place (the cursors of the pages already read would leave a gap), they are counted by
 * `activityHeadQuery` and taken in when the person asks, or when the list is at the top. `meta`
 * tells the event bridge to leave it alone, and it is dropped once nothing shows it.
 */
export const activityListQuery = (query: ActivityQuery) =>
  infiniteQueryOptions({
    queryKey: ['activity', 'list', query],
    initialPageParam: null as string | null,
    queryFn: ({ pageParam }) =>
      unwrap(commands.activityPage(query, pageParam, ACTIVITY_PAGE, zoneOf())),
    getNextPageParam: (last: ActivityTimeline) => last.next,
    staleTime: Number.POSITIVE_INFINITY,
    gcTime: 0,
    meta: { snapshot: true },
  });

/** The newest page for the same question, read again on every change: "↑ N new" counts from it. */
export const activityHeadQuery = (query: ActivityQuery) =>
  queryOptions({
    queryKey: ['activity', 'head', query],
    queryFn: () => unwrap(commands.activityPage(query, null, ACTIVITY_PAGE, zoneOf())),
    staleTime: Number.POSITIVE_INFINITY,
  });

/** Most pages read for the calendar's dots of one month: a busy month is 200 rows a page. */
const DAYS_MAX_PAGES = 25;

/**
 * The days that have Activity in `month` and the month on each side, for the calendar's dots: the
 * page's own question (Module, kinds, devices) over those days, read page by page. Read again each
 * time the calendar opens (Activity changes all the time), never kept.
 */
export const activityDaysQuery = (query: ActivityQuery, month: string) =>
  queryOptions({
    queryKey: ['activity', 'days', { ...query, from: undefined, to: undefined }, month],
    gcTime: 0,
    queryFn: async () => {
      const asked = { ...query, ...daysAround(month) };
      const days: string[] = [];
      let cursor: string | null = null;
      for (let i = 0; i < DAYS_MAX_PAGES; i++) {
        const page: ActivityTimeline = await unwrap(
          commands.activityPage(asked, cursor, 200, zoneOf()),
        );
        days.push(...daysOf([page]));
        cursor = page.next;
        if (cursor === null) break;
      }
      return [...new Set(days)];
    },
  });
