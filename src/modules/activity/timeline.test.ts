import { describe, expect, it } from 'vitest';
import type { ActivityDay, ActivityRowView } from '../../lib/ipc/bindings';
import {
  dataWithChangedRows,
  dayIndex,
  daysAround,
  itemsOf,
  localDate,
  mergeDays,
  newerThan,
  removesRows,
  sameRows,
  withAnchor,
  withChangedRows,
} from './timeline';

const MIN = 60_000;
const row = (key: string, at: number, id = 'a'): ActivityRowView => ({
  key,
  item: { module: 'todo', entity: 'task', id },
  kind: 'done',
  at,
  label: 'Done',
  detail: '',
  line: 'Done',
  excerpt: null,
  title: id,
  date: null,
  status: 'open',
  device_id: 'me',
  device: 'Mac',
  this_device: true,
  existed: false,
  source: null,
  origin: null,
  record: { device: 'me', seq: 1 },
  undoable: false,
  undone: false,
  undoes: null,
  clashes: [],
  link: null,
  conflict: null,
});
const day = (date: string, rows: ActivityRowView[]): ActivityDay => ({
  date,
  weekday: 'Wed',
  rows,
});
const T = 1_800_000_000_000;

describe('mergeDays', () => {
  it('joins a day cut at a page’s end into one day', () => {
    const merged = mergeDays([
      { days: [day('2026-12-03', [row('c', T)]), day('2026-12-02', [row('b', T - 1)])] },
      { days: [day('2026-12-02', [row('a', T - 2)])] },
    ]);
    expect(merged.map((d) => [d.date, d.rows.length])).toEqual([
      ['2026-12-03', 1],
      ['2026-12-02', 2],
    ]);
  });
});

describe('itemsOf', () => {
  it('puts a heading before each day', () => {
    const items = itemsOf([
      day('2026-12-03', [row('b', T, 'a')]),
      day('2026-12-02', [row('a', T - 1, 'b')]),
    ]);
    expect(items.map((i) => i.kind)).toEqual(['day', 'row', 'day', 'row']);
    expect(items[0]).toMatchObject({ date: '2026-12-03', count: 1 });
    expect(items[2]).toMatchObject({ date: '2026-12-02' });
  });

  it('marks only the last day as continuing when another page is still to load', () => {
    const days = [day('2026-12-03', [row('b', T, 'a')]), day('2026-12-02', [row('a', T - 1, 'b')])];
    const heads = (more: boolean) =>
      itemsOf(days, new Set(), false, more).flatMap((i) => (i.kind === 'day' ? [i.more] : []));
    expect(heads(true)).toEqual([false, true]);
    expect(heads(false)).toEqual([false, false]);
  });

  it('puts a hairline between rows of one day, never above the first row of a day', () => {
    const items = itemsOf([
      day('2026-12-03', [row('c', T, 'a'), row('b', T - 3 * MIN, 'b')]),
      day('2026-12-02', [row('a', T - 60 * MIN, 'c')]),
    ]);
    const rows = items.filter((i) => i.kind === 'row');
    expect(rows.map((i) => i.kind === 'row' && i.divided)).toEqual([false, true, false]);
  });

  it('folds a burst and unfolds it when its key is opened', () => {
    const rows = [row('c', T, 'a'), row('b', T - 3 * MIN, 'a'), row('a', T - 20 * MIN, 'a')];
    const closed = itemsOf([day('2026-12-03', rows)]);
    expect(closed.map((i) => i.kind)).toEqual(['day', 'burst', 'row']);
    const burst = closed[1];
    expect(burst).toMatchObject({ kind: 'burst', open: false });
    const opened = itemsOf([day('2026-12-03', rows)], new Set([burst?.key ?? '']));
    expect(opened.map((i) => i.kind)).toEqual(['day', 'burst', 'row', 'row', 'row']);
    expect(opened.filter((i) => i.kind === 'row' && i.nested)).toHaveLength(2);
  });

  it('never folds across days', () => {
    const items = itemsOf([
      day('2026-12-03', [row('b', T, 'a')]),
      day('2026-12-02', [row('a', T - MIN, 'a')]),
    ]);
    expect(items.some((i) => i.kind === 'burst')).toBe(false);
  });
});

describe('newerThan', () => {
  it('counts the rows of the newest page that sort after the row the list was drawn from', () => {
    const head = { days: [day('2026-12-03', [row('d', T), row('c', T - 1), row('b', T - 2)])] };
    expect(newerThan('b', head)).toBe(2);
    expect(newerThan('d', head)).toBe(0);
  });

  it('counts nothing without a head', () => {
    expect(newerThan('a', undefined)).toBe(0);
  });

  it('counts every row of the head when the list drawn from was empty', () => {
    expect(newerThan(null, { days: [day('2026-12-03', [row('d', T), row('c', T - 1)])] })).toBe(2);
    expect(newerThan(null, { days: [] })).toBe(0);
  });
});

describe('sameRows', () => {
  const page = (...rows: ReturnType<typeof row>[]) => ({ days: [day('2026-12-03', rows)] });

  it('is true for the same rows and false when one was added, removed or changed', () => {
    expect(sameRows(page(row('b', T)), page(row('b', T)))).toBe(true);
    expect(sameRows(page(row('b', T)), page(row('c', T), row('b', T)))).toBe(false);
    expect(sameRows(page(row('b', T)), { days: [] })).toBe(false);
    expect(sameRows(page(row('b', T)), page({ ...row('b', T), status: 'done' }))).toBe(false);
  });
});

describe('localDate', () => {
  it('reads the local day', () => {
    expect(localDate(new Date(2026, 11, 3, 23, 59))).toBe('2026-12-03');
  });
});

describe('removesRows', () => {
  const page = (next: string | null, ...rows: ReturnType<typeof row>[]) => ({
    days: rows.length ? [day('2026-12-03', rows)] : [],
    next,
  });

  it('is true when the head is empty or lost a row inside its range', () => {
    expect(removesRows(page(null, row('b', T), row('a', T)), page(null))).toBe(true);
    expect(
      removesRows(
        page('x', row('c', T), row('b', T), row('a', T)),
        page('x', row('c', T), row('a', T)),
      ),
    ).toBe(true);
  });

  it('is false for added rows, and for rows that only slid off the end of a full page', () => {
    expect(removesRows(page(null, row('b', T)), page(null, row('c', T), row('b', T)))).toBe(false);
    expect(
      removesRows(page('x', row('b', T), row('a', T)), page('x', row('c', T), row('b', T))),
    ).toBe(false);
  });

  it('is false for the same rows', () => {
    expect(removesRows(page(null, row('b', T)), page(null, row('b', T)))).toBe(false);
  });
});

describe('itemsOf explainer', () => {
  it('puts the explainer first and the first day after it', () => {
    const items = itemsOf([day('2026-12-03', [row('a', T)])], new Set(), true);
    expect(items[0]?.kind).toBe('explainer');
    expect(items[1]).toMatchObject({ kind: 'day' });
  });
});

describe('withChangedRows', () => {
  const page = (...rows: ReturnType<typeof row>[]) => ({
    days: [day('2026-12-03', rows)],
    next: null,
  });
  const waiting = { ...row('b', T), kind: 'conflict', conflict: 'c1', line: 'waiting for you' };
  const settled = { ...waiting, conflict: null, line: 'Merged both versions' };

  it('puts a row that changed in place (a Conflict resolved elsewhere) wherever it is read', () => {
    const pages = [page(row('c', T)), page(waiting)];
    const next = withChangedRows(pages, page(row('c', T), settled));
    expect(next[1]?.days[0]?.rows[0]).toEqual(settled);
    expect(next[0]).toEqual(pages[0]);
  });

  it('leaves rows the head does not show, and returns the same pages when nothing differs', () => {
    const pages = [page(waiting)];
    expect(withChangedRows(pages, page(row('z', T + 1)))).toBe(pages);
    expect(withChangedRows(pages, page(waiting))).toBe(pages);
  });
});

describe('dataWithChangedRows', () => {
  const page = (...rows: ReturnType<typeof row>[]) => ({
    days: [day('2026-12-03', rows)],
    next: null,
  });
  const waiting = { ...row('b', T), kind: 'conflict', conflict: 'c1', line: 'waiting for you' };
  const settled = { ...waiting, conflict: null, line: 'Merged both versions' };

  it('corrects the pages the cache holds now, so a list read again is never put back', () => {
    // The page drew [b]; the list was then read again and holds the new row n above it.
    const current = { pages: [page(row('n', T + 1), waiting)], pageParams: [null] };
    const next = dataWithChangedRows(current, page(row('n', T + 1), settled));
    expect(next?.pages[0]?.days[0]?.rows).toEqual([row('n', T + 1), settled]);
    expect(next?.pageParams).toBe(current.pageParams);
  });

  it('returns the same data when nothing differs, and nothing for no data', () => {
    const current = { pages: [page(waiting)], pageParams: [null] };
    expect(dataWithChangedRows(current, page(waiting))).toBe(current);
    expect(dataWithChangedRows(undefined, page(waiting))).toBeUndefined();
  });
});

describe('jumping to a day', () => {
  const base = { modules: [], devices: [] };

  it('starts the feed at the day: the question ends there', () => {
    expect(withAnchor(base, null)).toBe(base);
    expect(withAnchor(base, '2026-11-20')).toEqual({ ...base, to: '2026-11-20' });
  });

  it('never reaches past a date range that already ends earlier', () => {
    expect(withAnchor({ ...base, to: '2026-11-10' }, '2026-11-20').to).toBe('2026-11-10');
    expect(withAnchor({ ...base, to: '2026-11-30' }, '2026-11-20').to).toBe('2026-11-20');
  });

  it('reads the month on show and its two neighbours', () => {
    expect(daysAround('2026-12')).toEqual({ from: '2026-11-01', to: '2027-01-31' });
    expect(daysAround('2026-03')).toEqual({ from: '2026-02-01', to: '2026-04-30' });
    expect(daysAround('2028-03').from).toBe('2028-02-01');
  });

  it('finds the line of a day heading in the drawn list', () => {
    const items = itemsOf([
      day('2026-12-02', [row('a', 2 * MIN)]),
      day('2026-12-01', [row('b', MIN)]),
    ]);
    expect(dayIndex(items, '2026-12-01')).toBe(2);
    expect(dayIndex(items, '2026-11-01')).toBe(-1);
  });
});
