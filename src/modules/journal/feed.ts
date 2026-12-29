import type { CommentWithFiles, Entry, Page } from '../../lib/ipc/bindings';
import { localDateString, monthLabel } from './dates';

/**
 * One row of the virtual feed: a Page with the Task Comments written on its day, or the faint
 * divider before the first Page of a month.
 */
export type FeedItem =
  | { kind: 'page'; key: string; page: Page; comments: CommentWithFiles[] }
  | { kind: 'month'; key: string; label: string };

/** One thing on a day, in time order: a Journal line or a Task's Comment. */
export type DayRow =
  | { kind: 'entry'; entry: Entry }
  | { kind: 'comment'; comment: CommentWithFiles };

/** The Page's Journal lines and the comments on its day, merged by the time each was written. */
export function dayRows(page: Page, comments: CommentWithFiles[]): DayRow[] {
  const timed: { at: number; row: DayRow }[] = [
    ...page.entries.map((entry) => ({
      at: entry.written_at,
      row: { kind: 'entry' as const, entry },
    })),
    ...comments.map((comment) => ({
      at: comment.comment.created_at,
      row: { kind: 'comment' as const, comment },
    })),
  ];
  return timed.sort((a, b) => a.at - b.at).map((t) => t.row);
}

/** A Task's latest comment among the loaded ones (the one just posted to it); null when none. */
export function newestCommentOf(
  comments: CommentWithFiles[],
  taskId: string,
): CommentWithFiles | null {
  return comments.reduce<CommentWithFiles | null>(
    (found, c) =>
      c.comment.task_id === taskId &&
      (found === null || c.comment.created_at >= found.comment.created_at)
        ? c
        : found,
    null,
  );
}

/** The day range the comments are loaded for: from the oldest loaded Page (the start when the end is reached) to Today or the newest Page. */
export function commentRange(
  loaded: Page[],
  today: string,
  reachesToday: boolean,
  reachesEnd: boolean,
): { first: string; last: string } {
  const newest = loaded[0]?.date ?? today;
  const oldest = loaded.at(-1)?.date ?? today;
  const last = reachesToday ? (newest > today ? newest : today) : newest;
  return { first: reachesEnd ? '0001-01-01' : oldest, last };
}

/** The Comments written on the days of `range`: one held over from another window shows none. */
export function commentsWithin(
  comments: CommentWithFiles[],
  range: { first: string; last: string },
): CommentWithFiles[] {
  return comments.filter((c) => {
    const day = localDateString(new Date(c.comment.created_at));
    return day >= range.first && day <= range.last;
  });
}

/** How many future Pages (after `today`) are among the loaded Pages. */
export function upcomingCount(pages: Page[], today: string): number {
  return pages.filter((p) => p.date > today).length;
}

/**
 * The loaded Pages without the Entry the composer is still writing (it joins the feed when
 * finished). Counts follow; a Page left with nothing because of it goes too.
 */
export function withoutEntry(pages: Page[], id: string | null): Page[] {
  if (id === null || !pages.some((p) => p.entries.some((e) => e.id === id))) return pages;
  return pages.flatMap((page) => {
    const hidden = page.entries.find((e) => e.id === id);
    if (!hidden) return [page];
    if (page.entries.length === 1) return [];
    return [
      {
        ...page,
        entries: page.entries.filter((e) => e.id !== id),
        entry_count: page.entry_count - 1,
        word_count: page.word_count - hidden.word_count,
      },
    ];
  });
}

/**
 * Turns the loaded Pages (newest first, as they load) into feed rows, oldest first: the feed reads
 * like a chat, with the newest at the bottom beside the composer. Today's Page is there, empty if
 * nothing is written on it, once the window reaches it (`reachesToday`: no newer Pages are left to
 * load; a window opened on a far date has not reached it yet); a Journal with no Pages at all stays
 * empty (the first-run state). A day with Task Comments but no Journal line gets a Page too, with
 * nothing but those comments. Future Pages sit below Today. A month divider sits where the month
 * changes, never above the first row.
 */
export function buildFeed(
  pages: Page[],
  today: string,
  reachesToday = true,
  comments: CommentWithFiles[] = [],
): FeedItem[] {
  if (pages.length === 0 && comments.length === 0) return [];
  const byDay = new Map<string, CommentWithFiles[]>();
  for (const c of comments) {
    const day = localDateString(new Date(c.comment.created_at));
    byDay.set(day, [...(byDay.get(day) ?? []), c]);
  }
  const dated = new Set(pages.map((p) => p.date));
  // Beyond the newest loaded Page a window that has not reached Today shows no comment-only day.
  const newest = pages.reduce<string | null>(
    (m, p) => (m === null || p.date > m ? p.date : m),
    null,
  );
  const inWindow = (day: string) => reachesToday || (newest !== null && day <= newest);
  const days = new Set([...byDay.keys()].filter((day) => !dated.has(day) && inWindow(day)));
  if (reachesToday && !dated.has(today)) days.add(today);
  const all = [
    ...pages,
    ...[...days].map((date): Page => ({ date, entry_count: 0, word_count: 0, entries: [] })),
  ].sort((a, b) => a.date.localeCompare(b.date));

  const items: FeedItem[] = [];
  let month: string | null = null;
  for (const page of all) {
    const m = page.date.slice(0, 7);
    if (month !== null && m !== month) {
      items.push({ kind: 'month', key: `month-${m}`, label: monthLabel(page.date) });
    }
    month = m;
    items.push({
      kind: 'page',
      key: `page-${page.date}`,
      page,
      comments: byDay.get(page.date) ?? [],
    });
  }
  return items;
}

/** Where the Journal opens: Today's Page (at the top of the view), or the first row when it is not loaded. */
export function openIndex(feed: FeedItem[], today: string): number {
  return Math.max(0, pageIndex(feed, today));
}

/** Where "Upcoming" scrolls to: the first future Page row (or the month divider before it); -1 when none is loaded. */
export function upcomingIndex(feed: FeedItem[], today: string): number {
  const i = feed.findIndex((r) => r.kind === 'page' && r.page.date > today);
  return i > 0 && feed[i - 1]?.kind === 'month' ? i - 1 : i;
}

/** Index of the Page row for `date`, or -1 when it is not loaded (yet). */
export function pageIndex(feed: FeedItem[], date: string): number {
  return feed.findIndex((i) => i.kind === 'page' && i.page.date === date);
}

/** The date of the Page being read at row `index`: the nearest Page row at or above it. */
export function pageAt(feed: FeedItem[], index: number): string | null {
  for (let i = Math.min(index, feed.length - 1); i >= 0; i--) {
    const item = feed[i];
    if (item?.kind === 'page') return item.page.date;
  }
  return null;
}

/**
 * What the Calendar opens on: the month of the Page in view with that day highlighted; Today when
 * no Page is in view.
 */
export function calendarStart(
  inView: string | null,
  today: string,
): { month: string; selected: string } {
  const date = inView ?? today;
  return { month: date.slice(0, 7), selected: date };
}
