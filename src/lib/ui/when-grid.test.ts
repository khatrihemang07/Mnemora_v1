import { describe, expect, it } from 'vitest';
import {
  daysBetween,
  dayText,
  popoverQuickDays,
  quickDays,
  weekdayOf,
  weekStartOf,
} from './when-grid';

// 21 October 2026 is a Wednesday.
const TODAY = '2026-10-21';

describe('weekStartOf', () => {
  it('is the Monday or the Sunday that starts the week', () => {
    expect(weekStartOf(TODAY, 'mon')).toBe('2026-10-19');
    expect(weekStartOf(TODAY, 'sun')).toBe('2026-10-18');
  });

  it('is the day itself when it starts the week, and handles Sunday on a Monday week', () => {
    expect(weekStartOf('2026-10-19', 'mon')).toBe('2026-10-19');
    expect(weekStartOf('2026-10-18', 'mon')).toBe('2026-10-12');
    expect(weekStartOf('2026-10-18', 'sun')).toBe('2026-10-18');
  });
});

describe('quickDays', () => {
  const keys = (today: string, ws: 'mon' | 'sun' = 'mon') =>
    Object.fromEntries(quickDays(today, ws).map((d) => [d.key, d.date]));

  it('gives today, tomorrow, the coming Saturday and next Monday on a Wednesday', () => {
    expect(keys(TODAY)).toEqual({
      today: '2026-10-21',
      tomorrow: '2026-10-22',
      weekend: '2026-10-24',
      next_week: '2026-10-26',
    });
    expect(quickDays(TODAY, 'mon').map((d) => d.hint)).toEqual(['Wed', 'Thu', 'Sat', 'Mon']);
  });

  it('makes Weekend today on a Saturday or a Sunday', () => {
    expect(keys('2026-10-24').weekend).toBe('2026-10-24');
    expect(keys('2026-10-25').weekend).toBe('2026-10-25');
    expect(keys('2026-10-23').weekend).toBe('2026-10-24');
    expect(keys('2026-10-19').weekend).toBe('2026-10-24');
  });

  it('makes Next week the first day of next week from the Week start Preference', () => {
    expect(keys(TODAY, 'sun').next_week).toBe('2026-10-25');
    expect(quickDays(TODAY, 'sun')[3]?.hint).toBe('Sun');
    // On the last day of a Monday week, next week starts tomorrow.
    expect(keys('2026-10-25', 'mon').next_week).toBe('2026-10-26');
    expect(keys('2026-10-25', 'sun').next_week).toBe('2026-11-01');
  });
});

describe('dates', () => {
  it('counts days between and names weekdays', () => {
    expect(daysBetween('2026-10-21', '2026-10-24')).toBe(3);
    expect(daysBetween('2026-10-21', '2026-10-20')).toBe(-1);
    expect(daysBetween('2026-12-31', '2027-01-01')).toBe(1);
    expect(weekdayOf(TODAY)).toBe(3);
  });

  it('writes a day with the year only when it is not this year', () => {
    expect(dayText('2026-10-23', TODAY)).toBe('Fri 23 Oct');
    expect(dayText('2027-01-05', TODAY)).toBe('Tue 5 Jan 2027');
  });
});

describe('popoverQuickDays', () => {
  const rows = (today: string, picked: string | null, ws: 'mon' | 'sun' = 'mon') =>
    popoverQuickDays(today, ws, picked).map((d) => [d.label, d.hint]);

  it('words the weekend and dates Next week', () => {
    expect(rows(TODAY, null)).toEqual([
      ['Today', 'Wed'],
      ['Tomorrow', 'Thu'],
      ['This weekend', 'Sat'],
      ['Next week', 'Mon 26 Oct'],
    ]);
  });

  it('offers Later this week in Tomorrow’s place once Tomorrow is the date', () => {
    expect(rows(TODAY, '2026-10-22')).toEqual([
      ['Today', 'Wed'],
      ['Later this week', 'Fri'],
      ['This weekend', 'Sat'],
      ['Next week', 'Mon 26 Oct'],
    ]);
  });

  it('has no Later this week when two days on is the weekend or next week', () => {
    // Thursday: two days on is Saturday.
    expect(rows('2026-10-22', '2026-10-23').map((r) => r[0])).toEqual([
      'Today',
      'This weekend',
      'Next week',
    ]);
    // Sunday: two days on is Tuesday of the next week (Monday weeks).
    expect(rows('2026-10-25', '2026-10-26').map((r) => r[0])).toEqual(['Today', 'This weekend']);
  });

  it('leaves out the day that is already the date', () => {
    expect(rows(TODAY, TODAY).map((r) => r[0])).toEqual(['Tomorrow', 'This weekend', 'Next week']);
    expect(rows(TODAY, '2026-10-23').map((r) => r[0])).toContain('Tomorrow');
  });
});
