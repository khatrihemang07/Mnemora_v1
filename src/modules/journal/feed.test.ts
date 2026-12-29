import { describe, expect, it } from 'vitest';
import type { CommentWithFiles, Entry, Page } from '../../lib/ipc/bindings';
import { dayHeading } from '../../lib/time/day-heading';
import { localDateString } from './dates';
import {
  buildFeed,
  calendarStart,
  commentRange,
  dayRows,
  type FeedItem,
  newestCommentOf,
  openIndex,
  pageAt,
  pageIndex,
  upcomingCount,
  upcomingIndex,
  withoutEntry,
} from './feed';

const page = (date: string, entry_count = 1): Page => ({
  date,
  entry_count,
  word_count: entry_count * 3,
  entries: [],
});
const kinds = (items: FeedItem[]) =>
  items.map((i) => (i.kind === 'page' ? i.page.date : `# ${i.label}`));

describe('buildFeed', () => {
  // Pages are loaded newest first; the feed reads oldest first, like a chat.
  it('is empty on a first run, so the empty state can show', () => {
    expect(buildFeed([], '2026-10-20')).toEqual([]);
  });
  it('always has Today, empty when nothing is written on it', () => {
    const items = buildFeed([page('2026-10-19')], '2026-10-20');
    expect(kinds(items)).toEqual(['2026-10-19', '2026-10-20']);
    const last = items[1];
    expect(last?.kind === 'page' && last.page.entry_count).toBe(0);
  });
  it('leaves Today out while the window has not reached it', () => {
    expect(kinds(buildFeed([page('2025-03-02'), page('2025-03-01')], '2026-10-20', false))).toEqual(
      ['2025-03-01', '2025-03-02'],
    );
  });
  it('does not duplicate a Today that has Entries', () => {
    expect(kinds(buildFeed([page('2026-10-20'), page('2026-10-19')], '2026-10-20'))).toEqual([
      '2026-10-19',
      '2026-10-20',
    ]);
  });
  it('slots Today above future Pages, with a month divider where the month changes', () => {
    expect(kinds(buildFeed([page('2026-10-25'), page('2026-10-19')], '2026-10-20'))).toEqual([
      '2026-10-19',
      '2026-10-20',
      '2026-10-25',
    ]);
    expect(
      kinds(buildFeed([page('2026-11-02'), page('2026-10-20'), page('2026-10-19')], '2026-10-20')),
    ).toEqual(['2026-10-19', '2026-10-20', '# November 2026', '2026-11-02']);
  });
  it('puts a month divider before the first Page of each newer month, never at the top', () => {
    const items = buildFeed(
      [
        page('2026-10-20'),
        page('2026-10-02'),
        page('2026-09-30'),
        page('2026-09-01'),
        page('2026-08-15'),
      ],
      '2026-10-20',
    );
    expect(kinds(items)).toEqual([
      '2026-08-15',
      '# September 2026',
      '2026-09-01',
      '2026-09-30',
      '# October 2026',
      '2026-10-02',
      '2026-10-20',
    ]);
  });
  it('keys items uniquely', () => {
    const items = buildFeed([page('2026-10-20'), page('2025-01-01')], '2026-10-20');
    expect(new Set(items.map((i) => i.key)).size).toBe(items.length);
  });
});

describe('upcomingCount', () => {
  it('counts only Pages after today', () => {
    const pages = [page('2027-01-01'), page('2026-10-21'), page('2026-10-20'), page('2026-10-19')];
    expect(upcomingCount(pages, '2026-10-20')).toBe(2);
    expect(upcomingCount([], '2026-10-20')).toBe(0);
    expect(upcomingCount([page('2026-10-20')], '2026-10-20')).toBe(0);
  });
  it('never counts the empty Today the feed adds', () => {
    const items = buildFeed([page('2026-10-22'), page('2026-10-21')], '2026-10-20');
    const pages = items.flatMap((i) => (i.kind === 'page' ? [i.page] : []));
    expect(upcomingCount(pages, '2026-10-20')).toBe(2);
  });
});

describe('opening, finding and reading Pages', () => {
  const feed = buildFeed(
    [page('2026-10-22'), page('2026-10-21'), page('2026-10-20'), page('2026-09-30')],
    '2026-10-20',
  );
  it('opens on Today, wherever it sits; the top when it is not loaded', () => {
    expect(feed.map((i) => i.key)).toEqual([
      'page-2026-09-30',
      'month-2026-10',
      'page-2026-10-20',
      'page-2026-10-21',
      'page-2026-10-22',
    ]);
    expect(openIndex(feed, '2026-10-20')).toBe(2);
    expect(openIndex(buildFeed([page('2026-10-20')], '2026-10-20'), '2026-10-20')).toBe(0);
    expect(openIndex(buildFeed([page('2025-03-01')], '2026-10-20', false), '2026-10-20')).toBe(0);
    expect(openIndex([], '2026-10-20')).toBe(0);
  });
  it('finds a Page row by date', () => {
    expect(pageIndex(feed, '2026-10-20')).toBe(2);
    expect(pageIndex(feed, '2020-01-01')).toBe(-1);
  });
  it('reads the nearest Page at or above a row, skipping dividers', () => {
    expect(pageAt(feed, 0)).toBe('2026-09-30');
    expect(pageAt(feed, 1)).toBe('2026-09-30'); // the October divider
    expect(pageAt(feed, 2)).toBe('2026-10-20');
    expect(pageAt(feed, 99)).toBe('2026-10-22');
    expect(pageAt([], 0)).toBeNull();
  });
});

describe('upcomingIndex', () => {
  it('is the first future Page row, or the divider just before it', () => {
    const sameMonth = buildFeed(
      [page('2026-10-22'), page('2026-10-21'), page('2026-10-20')],
      '2026-10-20',
    );
    expect(upcomingIndex(sameMonth, '2026-10-20')).toBe(1);
    const newMonth = buildFeed([page('2026-11-02'), page('2026-10-20')], '2026-10-20');
    expect(newMonth.map((i) => i.key)).toEqual([
      'page-2026-10-20',
      'month-2026-11',
      'page-2026-11-02',
    ]);
    expect(upcomingIndex(newMonth, '2026-10-20')).toBe(1);
  });
  it('is -1 with no future Pages loaded', () => {
    expect(upcomingIndex(buildFeed([page('2026-10-19')], '2026-10-20'), '2026-10-20')).toBe(-1);
  });
});

describe('calendarStart', () => {
  it('opens on the month of the Page in view with that day selected', () => {
    expect(calendarStart('2026-09-30', '2026-10-20')).toEqual({
      month: '2026-09',
      selected: '2026-09-30',
    });
  });
  it('falls back to Today', () => {
    expect(calendarStart(null, '2026-10-20')).toEqual({ month: '2026-10', selected: '2026-10-20' });
  });
});

describe('withoutEntry', () => {
  const entry = (id: string, words: number) =>
    ({ id, word_count: words }) as unknown as Page['entries'][number];
  const full = (date: string, entries: Page['entries']): Page => ({
    date,
    entry_count: entries.length,
    word_count: entries.reduce((n, e) => n + e.word_count, 0),
    entries,
  });

  it('hides the Entry and takes it out of the Page counts', () => {
    const pages = [full('2026-10-20', [entry('a', 3), entry('b', 5)])];
    const [p] = withoutEntry(pages, 'b');
    expect(p?.entries.map((e) => e.id)).toEqual(['a']);
    expect(p?.entry_count).toBe(1);
    expect(p?.word_count).toBe(3);
  });
  it('drops a Page that held only that Entry', () => {
    const pages = [full('2026-10-20', [entry('a', 3)]), full('2026-10-19', [entry('b', 2)])];
    expect(withoutEntry(pages, 'a').map((p) => p.date)).toEqual(['2026-10-19']);
  });
  it('keeps a Page that was already empty', () => {
    const pages = [full('2026-10-20', [])];
    expect(withoutEntry(pages, 'a')).toEqual(pages);
  });
  it('returns the same Pages when nothing is composing or the Entry is not loaded', () => {
    const pages = [full('2026-10-20', [entry('a', 3)])];
    expect(withoutEntry(pages, null)).toBe(pages);
    expect(withoutEntry(pages, 'zzz')).toEqual(pages);
  });
});

describe('past midnight', () => {
  it('a clock tick across midnight moves Today: new empty Page, Yesterday badge, upcoming count', () => {
    const loaded = [page('2026-10-21'), page('2026-10-20')];
    const before = localDateString(new Date(2026, 9, 21, 23, 59, 59));
    const after = localDateString(new Date(2026, 9, 22, 0, 0, 0));
    expect(before).toBe('2026-10-21');
    expect(after).toBe('2026-10-22');

    const datesOf = (today: string) =>
      buildFeed(loaded, today).flatMap((i) => (i.kind === 'page' ? [i.page.date] : []));
    expect(datesOf(before)).toEqual(['2026-10-20', '2026-10-21']);
    expect(datesOf(after)).toEqual(['2026-10-20', '2026-10-21', '2026-10-22']);
    expect(dayHeading('2026-10-21', before).badge).toBe('Today');
    expect(dayHeading('2026-10-21', after).badge).toBe('Yesterday');
    expect(upcomingCount(loaded, after)).toBe(0);
  });
});

/** A Task's Comment written at local `day` `hh:mm` (the device's zone, as the screens read it). */
const commentAt = (
  id: string,
  day: string,
  hh: number,
  mm: number,
  body = id,
): CommentWithFiles => {
  const [y, m, d] = day.split('-').map(Number) as [number, number, number];
  return {
    comment: {
      id,
      task_id: `task-${id}`,
      body,
      edited: false,
      created_at: new Date(y, m - 1, d, hh, mm).getTime(),
      updated_at: new Date(y, m - 1, d, hh, mm).getTime(),
    },
    task_title: `Task ${id}`,
    attachments: [],
  };
};
const pageOf = (items: FeedItem[], date: string) => {
  const item = items.find((i) => i.kind === 'page' && i.page.date === date);
  return item?.kind === 'page' ? item : undefined;
};

describe('buildFeed with task comments', () => {
  it('puts a comment on the Page of the day it was written', () => {
    const items = buildFeed([page('2026-10-19')], '2026-10-20', true, [
      commentAt('a', '2026-10-19', 9, 0),
    ]);
    expect(pageOf(items, '2026-10-19')?.comments.map((c) => c.comment.id)).toEqual(['a']);
    expect(pageOf(items, '2026-10-20')?.comments).toEqual([]);
  });
  it('gives a day that only has comments a Page, in the feed order', () => {
    const items = buildFeed([page('2026-10-19')], '2026-10-20', true, [
      commentAt('lonely', '2026-10-15', 12, 0),
    ]);
    expect(kinds(items)).toEqual(['2026-10-15', '2026-10-19', '2026-10-20']);
    const lonely = pageOf(items, '2026-10-15');
    expect(lonely?.page.entry_count).toBe(0);
    expect(lonely?.comments.map((c) => c.comment.id)).toEqual(['lonely']);
  });
  it('shows a comment-only Today even when no Journal line is written', () => {
    const items = buildFeed([], '2026-10-20', true, [commentAt('t', '2026-10-20', 8, 0)]);
    expect(kinds(items)).toEqual(['2026-10-20']);
    expect(pageOf(items, '2026-10-20')?.comments).toHaveLength(1);
  });
  it('leaves a comment out of a window that has not reached its day', () => {
    const items = buildFeed([page('2025-03-02')], '2026-10-20', false, [
      commentAt('later', '2026-10-20', 8, 0),
    ]);
    expect(kinds(items)).toEqual(['2025-03-02']);
  });
});

describe('dayRows', () => {
  const entry = (id: string, written_at: number): Entry => ({
    id,
    page_date: '2026-10-19',
    body: id,
    written_at,
    written_offset_min: 0,
    written_tz: 'UTC',
    edited_at: null,
    word_count: 1,
    created_at: written_at,
    updated_at: written_at,
  });
  it('orders Journal lines and comments by the time each was written', () => {
    const day: Page = {
      date: '2026-10-19',
      entry_count: 2,
      word_count: 2,
      entries: [
        entry('morning', new Date(2026, 9, 19, 8, 0).getTime()),
        entry('evening', new Date(2026, 9, 19, 20, 0).getTime()),
      ],
    };
    const rows = dayRows(day, [
      commentAt('noon', '2026-10-19', 12, 0),
      commentAt('late', '2026-10-19', 23, 0),
    ]);
    expect(rows.map((r) => (r.kind === 'entry' ? r.entry.id : r.comment.comment.id))).toEqual([
      'morning',
      'noon',
      'evening',
      'late',
    ]);
  });
});

describe('commentRange', () => {
  it('runs from the oldest loaded Page to Today, or from the start when the end is reached', () => {
    const loaded = [page('2026-10-19'), page('2026-10-10')];
    expect(commentRange(loaded, '2026-10-20', true, false)).toEqual({
      first: '2026-10-10',
      last: '2026-10-20',
    });
    expect(commentRange(loaded, '2026-10-20', true, true).first).toBe('0001-01-01');
  });
  it('stops at the newest loaded Page while the window has not reached Today', () => {
    expect(commentRange([page('2025-03-02')], '2026-10-20', false, false)).toEqual({
      first: '2025-03-02',
      last: '2025-03-02',
    });
  });
  it('starts from Today on an empty window', () => {
    expect(commentRange([], '2026-10-20', true, false)).toEqual({
      first: '2026-10-20',
      last: '2026-10-20',
    });
  });
});

describe('newestCommentOf', () => {
  const on = (id: string, taskId: string, at: number) =>
    ({
      comment: { id, task_id: taskId, created_at: at },
      task_title: '',
      attachments: [],
    }) as unknown as Parameters<typeof newestCommentOf>[0][number];

  it("finds the Task's latest comment, the one just posted", () => {
    const list = [on('a', 't1', 1), on('c', 't2', 9), on('b', 't1', 5)];
    expect(newestCommentOf(list, 't1')?.comment.id).toBe('b');
    expect(newestCommentOf(list, 'none')).toBeNull();
  });
});
