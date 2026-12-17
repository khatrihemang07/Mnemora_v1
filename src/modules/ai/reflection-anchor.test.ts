import { describe, expect, it } from 'vitest';
import { type Landing, landOn } from './reflection-anchor';

const base = (extra: Partial<Landing> = {}): Landing => ({
  weekStart: 'mon',
  anchor: null,
  days: [],
  keptDays: [],
  today: '2026-12-17',
  hour: 10,
  ...extra,
});

describe('landing on a smaller kind', () => {
  it('goes to the anchor Day when it lies inside the period', () => {
    expect(landOn('month', '2026-11-01', 'day', base({ anchor: '2026-11-18' }))).toBe('2026-11-18');
    expect(landOn('week', '2026-11-16', 'day', base({ anchor: '2026-11-19' }))).toBe('2026-11-19');
  });

  it('goes to the Week holding the anchor Day from a Month', () => {
    expect(landOn('month', '2026-11-01', 'week', base({ anchor: '2026-11-18' }))).toBe(
      '2026-11-16',
    );
  });

  it('with no anchor inside, takes the latest finished Day with records or a Reflection', () => {
    const days = ['2026-10-18', '2026-11-04', '2026-11-27'];
    expect(landOn('month', '2026-11-01', 'day', base({ anchor: '2026-12-09', days }))).toBe(
      '2026-11-27',
    );
    expect(landOn('month', '2026-11-01', 'day', base({ days, keptDays: ['2026-11-29'] }))).toBe(
      '2026-11-29',
    );
    expect(landOn('month', '2026-11-01', 'week', base({ days }))).toBe('2026-11-23');
  });

  it('never lands on an unfinished Day', () => {
    const days = ['2026-12-10', '2026-12-17'];
    expect(landOn('month', '2026-12-01', 'day', base({ days }))).toBe('2026-12-10');
    expect(landOn('week', '2026-12-14', 'day', base({ days: ['2026-12-17'] }))).toBe('2026-12-14');
  });

  it('falls back to the period start (a Week from a Month: the first Week it owns)', () => {
    expect(landOn('month', '2026-11-01', 'day', base())).toBe('2026-11-01');
    expect(landOn('month', '2026-11-01', 'week', base())).toBe('2026-11-02');
    expect(landOn('week', '2026-11-30', 'day', base())).toBe('2026-12-01');
  });
});

describe('landing on a larger kind', () => {
  it('takes the period holding the anchor Day', () => {
    expect(landOn('day', '2026-12-09', 'week', base({ anchor: '2026-12-09' }))).toBe('2026-12-07');
    expect(landOn('day', '2026-12-09', 'month', base({ anchor: '2026-12-09' }))).toBe('2026-12-01');
  });

  it('a Week always goes to its owner Month, even when the anchor Day lies in the other month', () => {
    // Week 30 Nov - 6 Dec belongs to December.
    expect(landOn('week', '2026-11-30', 'month', base({ anchor: '2026-11-30' }))).toBe(
      '2026-12-01',
    );
  });

  it('a Week with no anchor inside goes to its owner Month', () => {
    expect(landOn('week', '2026-11-30', 'month', base())).toBe('2026-12-01');
    expect(landOn('week', '2026-11-30', 'month', base({ anchor: '2026-10-05' }))).toBe(
      '2026-12-01',
    );
  });
});

describe('round trips do not drift', () => {
  const trip = (day: string, weekStart: 'mon' | 'sun' = 'mon') => {
    const ctx = base({ anchor: day, weekStart });
    const week = landOn('day', day, 'week', ctx);
    const month = landOn('week', week, 'month', ctx);
    const weekAgain = landOn('month', month, 'week', ctx);
    return landOn('week', weekAgain, 'day', ctx);
  };

  it('Day, Week, Month, Week, Day comes back to the same Day', () => {
    for (const day of ['2026-11-30', '2026-12-01', '2026-12-09', '2026-10-31', '2026-11-01'])
      expect(trip(day)).toBe(day);
    expect(trip('2026-11-29', 'sun')).toBe('2026-11-29');
  });

  it('Day 30 Nov, Week, Month (December), Week, Day returns to 30 Nov through the anchor', () => {
    const ctx = base({ anchor: '2026-11-30' });
    const week = landOn('day', '2026-11-30', 'week', ctx);
    const month = landOn('week', week, 'month', ctx);
    expect(month).toBe('2026-12-01');
    const weekAgain = landOn('month', month, 'week', ctx);
    expect(landOn('week', weekAgain, 'day', ctx)).toBe('2026-11-30');
  });

  it('Month, Day, Month comes back to the Month', () => {
    const ctx = base({ days: ['2026-11-27'] });
    const day = landOn('month', '2026-11-01', 'day', ctx);
    expect(landOn('day', day, 'month', { ...ctx, anchor: day })).toBe('2026-11-01');
  });
});
