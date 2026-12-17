import type { ActivityDay, ActivityQuery, ActivityRowView } from '../../lib/ipc/bindings';
import { addDays, shiftMonth } from '../../lib/ui/calendar';
import { foldBursts } from './fold';

/** One line of the virtual list: a day's heading, a row, or a burst of one item's rows. */
export type TimelineItem =
  | {
      kind: 'day';
      key: string;
      date: string;
      count: number;
      /** More of this day is still to load, so `count` is the rows read so far ("50+"). */
      more: boolean;
    }
  /** `divided`: another row of the same day is above, so a hairline separates them (ListRow). */
  | { kind: 'row'; key: string; row: ActivityRowView; nested: boolean; divided: boolean }
  | { kind: 'burst'; key: string; rows: ActivityRowView[]; open: boolean; divided: boolean }
  /** The first-open explainer card, the first line of the list so it scrolls away with it. */
  | { kind: 'explainer'; key: string };

const pad = (n: number) => String(n).padStart(2, '0');

/** The local `YYYY-MM-DD` of a date. */
export const localDate = (d: Date): string =>
  `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`;

/** Pages put side by side: a day that was cut at a page's end continues on the next, as one day. */
export function mergeDays(pages: { days: ActivityDay[] }[]): ActivityDay[] {
  const days: ActivityDay[] = [];
  for (const page of pages) {
    for (const day of page.days) {
      const last = days[days.length - 1];
      if (last && last.date === day.date)
        days[days.length - 1] = { ...last, rows: [...last.rows, ...day.rows] };
      else days.push(day);
    }
  }
  return days;
}

/**
 * The days as the list draws them: a heading per day (the shared DayHeading), then the day's
 * rows with the bursts folded, and the rows of the bursts in `opened` unfolded under their header.
 * `more` says the list has another page: the last day may continue on it, so its count is a floor.
 */
export function itemsOf(
  days: ActivityDay[],
  opened: ReadonlySet<string> = new Set(),
  explainer = false,
  more = false,
): TimelineItem[] {
  const items: TimelineItem[] = [];
  if (explainer) items.push({ kind: 'explainer', key: 'explainer' });
  for (const [index, day] of days.entries()) {
    items.push({
      kind: 'day',
      key: `day:${day.date}`,
      date: day.date,
      count: day.rows.length,
      more: more && index === days.length - 1,
    });
    let divided = false;
    for (const folded of foldBursts(day.rows)) {
      if (folded.kind === 'row') {
        items.push({ kind: 'row', key: folded.key, row: folded.row, nested: false, divided });
        divided = true;
        continue;
      }
      const open = opened.has(folded.key);
      items.push({ kind: 'burst', key: folded.key, rows: folded.rows, open, divided });
      divided = true;
      if (open)
        for (const row of folded.rows) {
          items.push({ kind: 'row', key: row.key, row, nested: true, divided: true });
        }
    }
  }
  return items;
}

/** A first guess of an item's height in px (rows are measured once shown). */
export function estimate(item: TimelineItem): number {
  if (item.kind === 'day') return 48;
  if (item.kind === 'burst') return 64;
  if (item.kind === 'explainer') return 140;
  return item.row.excerpt ? 78 : 62;
}

/** Scrolled this near the top (px) the list takes in new rows at once instead of waiting. */
export const TOP_PX = 400;

/**
 * How many rows of the newest page are newer than `top`, the newest row the list was drawn from:
 * what the "↑ N new" pill says. Rows sort as text by their key, newest last. A list drawn from
 * nothing (`top` null) has every row of the head to show.
 */
export function newerThan(top: string | null, head: { days: ActivityDay[] } | undefined): number {
  if (!head) return 0;
  let n = 0;
  for (const day of head.days)
    for (const row of day.rows) if (top === null || row.key > top) n += 1;
  return n;
}

/**
 * Whether two newest pages hold the same rows, as drawn. False once a row was added, removed or
 * changed (an Undo takes rows away, a later change edits a status): the snapshot is then out of date.
 */
export function sameRows(a: { days: ActivityDay[] }, b: { days: ActivityDay[] }): boolean {
  return JSON.stringify(a.days) === JSON.stringify(b.days);
}

/**
 * The pages read so far with every row the newest page (`head`) now shows differently put as it is
 * there: a Conflict that was resolved on another device, a Task that was done since. Rows keep their
 * place, so no cursor moves and a scrolled list does not jump. Returns `pages` itself when nothing
 * differs.
 */
export function withChangedRows<T extends { days: ActivityDay[] }>(
  pages: T[],
  head: { days: ActivityDay[] },
): T[] {
  const now = new Map<string, ActivityRowView>();
  for (const day of head.days) for (const row of day.rows) now.set(row.key, row);
  let changed = false;
  const next = pages.map((page) => ({
    ...page,
    days: page.days.map((day) => ({
      ...day,
      rows: day.rows.map((row) => {
        const fresh = now.get(row.key);
        if (!fresh || JSON.stringify(fresh) === JSON.stringify(row)) return row;
        changed = true;
        return fresh;
      }),
    })),
  }));
  return changed ? next : pages;
}

/**
 * `data` (what the cache holds now) with every row `head` shows differently put as it is there, or
 * `data` itself when none differs. For a cache update: the pages read while the head arrived may
 * already be newer than the ones the page last drew, and must never be put back.
 */
export function dataWithChangedRows<D extends { pages: { days: ActivityDay[] }[] }>(
  data: D | undefined,
  head: { days: ActivityDay[] },
): D | undefined {
  if (!data) return data;
  const pages = withChangedRows(data.pages, head);
  return pages === data.pages ? data : { ...data, pages };
}

/**
 * Whether the newest page no longer holds a row the snapshot shows (Empty, Undo, a sync took it
 * away). Rows that only slid off the end of a full page do not count. Gone rows must not stay on
 * screen, so unlike added rows (a pill) they refresh the list even when it is scrolled.
 */
export function removesRows(
  snapshot: { days: ActivityDay[] },
  head: { days: ActivityDay[]; next: string | null },
): boolean {
  const kept = new Set<string>();
  let oldest: string | null = null;
  for (const day of head.days)
    for (const row of day.rows) {
      kept.add(row.key);
      if (oldest === null || row.key < oldest) oldest = row.key;
    }
  for (const day of snapshot.days)
    for (const row of day.rows) {
      if (kept.has(row.key)) continue;
      if (head.next === null || (oldest !== null && row.key > oldest)) return true;
    }
  return false;
}

/**
 * The question for a feed that starts at `anchor` (a day picked in the calendar, `YYYY-MM-DD`): it
 * ends that day, so only the days from there back are read (like the Journal's window that starts at
 * a far date). A date range that already ends earlier wins. No anchor: the question as it is.
 */
export function withAnchor(query: ActivityQuery, anchor: string | null): ActivityQuery {
  if (anchor === null) return query;
  return { ...query, to: query.to && query.to < anchor ? query.to : anchor };
}

/** The first and last day of `month` (`YYYY-MM`) and the month on each side: what the calendar marks. */
export function daysAround(month: string): { from: string; to: string } {
  return { from: `${shiftMonth(month, -1)}-01`, to: addDays(`${shiftMonth(month, 2)}-01`, -1) };
}

/** Where a day's heading sits in the drawn list, or -1 when that day is not loaded. */
export function dayIndex(items: TimelineItem[], date: string): number {
  return items.findIndex((item) => item.kind === 'day' && item.date === date);
}
