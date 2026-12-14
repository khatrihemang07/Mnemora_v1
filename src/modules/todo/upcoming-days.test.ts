import { describe, expect, it } from 'vitest';
import type { Task, TaskGroup } from '../../lib/ipc/bindings';
import {
  horizonEnd,
  INITIAL_DAYS,
  lastPickable,
  MAX_DAYS,
  topmostDay,
  weekOffset,
  withEmptyDays,
} from './upcoming-days';

const day = (date: string, n = 0): TaskGroup => ({
  key: { kind: 'day', date },
  adopt: [{ kind: 'day', date }],
  tasks: Array.from({ length: n }, (_, i) => ({ id: `${date}-${i}` }) as Task),
});
const overdue: TaskGroup = { key: { kind: 'overdue' }, adopt: [], tasks: [] };
const dates = (groups: TaskGroup[]) =>
  groups.map((g) => (g.key.kind === 'day' ? g.key.date : g.key.kind));

describe('withEmptyDays', () => {
  it('lists every day from today to the end, empty ones included, Overdue first', () => {
    const out = withEmptyDays([overdue, day('2026-12-16', 2)], '2026-12-14', '2026-12-17');
    expect(dates(out)).toEqual(['overdue', '2026-12-14', '2026-12-15', '2026-12-16', '2026-12-17']);
    expect(out[3]?.tasks).toHaveLength(2);
    expect(out[1]?.tasks).toEqual([]);
    expect(out[1]?.adopt).toEqual([{ kind: 'day', date: '2026-12-14' }]);
  });

  it('keeps a busy day past the end, so no Task is hidden', () => {
    const out = withEmptyDays([day('2027-03-01', 1)], '2026-12-14', '2026-12-15');
    expect(dates(out)).toEqual(['2026-12-14', '2026-12-15', '2027-03-01']);
  });
});

describe('the horizon', () => {
  it('starts INITIAL_DAYS after today and grows by what was asked, up to the cap', () => {
    expect(horizonEnd('2026-12-14', 0)).toBe('2027-02-12');
    expect(INITIAL_DAYS).toBe(60);
    expect(horizonEnd('2026-12-14', 30)).toBe('2027-03-14');
    expect(horizonEnd('2026-12-14', 100000)).toBe(lastPickable('2026-12-14'));
    expect(lastPickable('2026-12-14')).toBe('2028-12-12');
    expect(MAX_DAYS).toBe(730);
  });
});

describe('topmostDay', () => {
  const tops = [
    { date: 'a', top: -120 },
    { date: 'b', top: -60 },
    { date: 'c', top: 10 },
    { date: 'd', top: 70 },
  ];
  it('is the last day whose top has reached the line', () => {
    expect(topmostDay(tops, 0)).toBe('b');
    expect(topmostDay(tops, 10)).toBe('c');
    expect(topmostDay(tops, 69)).toBe('c');
  });
  it('is the first day when none has reached it, null for no days', () => {
    expect(topmostDay(tops, -500)).toBe('a');
    expect(topmostDay([], 0)).toBeNull();
  });
});

describe('weekOffset', () => {
  it('counts weeks from the week of today, never negative', () => {
    expect(weekOffset('2026-12-14', '2026-12-14', 'mon')).toBe(0);
    expect(weekOffset('2026-12-14', '2026-12-20', 'mon')).toBe(0);
    expect(weekOffset('2026-12-14', '2026-12-21', 'mon')).toBe(1);
    expect(weekOffset('2026-12-16', '2027-01-11', 'mon')).toBe(4);
    expect(weekOffset('2026-12-14', '2026-12-01', 'mon')).toBe(0);
    expect(weekOffset('2026-12-14', '2026-12-20', 'sun')).toBe(1);
  });
});
