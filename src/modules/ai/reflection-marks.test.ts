import { describe, expect, it } from 'vitest';
import type { ReflectionDates } from '../../lib/ipc/bindings';
import {
  CONFIRM_ABOVE,
  footerLabel,
  markDates,
  missingPeriods,
  needsConfirm,
  periodDisabled,
  periodMark,
  pickerMonths,
  requestEstimate,
  spanStarts,
  viewSpan,
  weekRowDays,
} from './reflection-marks';

const NOW = { today: '2026-12-17', hour: 9, weekStart: 'mon' as const };
const dates = (extra: Partial<ReflectionDates> = {}): ReflectionDates => ({
  earliest: '2026-10-05',
  days: [],
  weeks: [],
  months: [],
  kept: [],
  stale: [],
  ...extra,
});

describe('a period mark', () => {
  const d = dates({
    days: ['2026-12-14', '2026-12-15'],
    kept: [{ kind: 'day', start_date: '2026-12-14' }],
  });

  it('is filled when a Reflection is kept', () => {
    expect(periodMark('day', '2026-12-14', d)).toBe('kept');
  });

  it('is hollow when there are records and no Reflection', () => {
    expect(periodMark('day', '2026-12-15', d)).toBe('can');
  });

  it('is none when the period is quiet', () => {
    expect(periodMark('day', '2026-12-16', d)).toBe('quiet');
  });

  it('keeps one mark per kind: a kept Day says nothing of its Week', () => {
    expect(periodMark('week', '2026-12-14', d)).toBe('quiet');
  });

  it('a kept Reflection counts even when nothing is left to read', () => {
    expect(
      periodMark(
        'month',
        '2026-12-01',
        dates({ kept: [{ kind: 'month', start_date: '2026-12-01' }] }),
      ),
    ).toBe('kept');
  });
});

describe('the days a picker marks', () => {
  it('splits a kind into kept and can make', () => {
    const d = dates({
      weeks: ['2026-12-07', '2026-12-14'],
      kept: [
        { kind: 'week', start_date: '2026-12-07' },
        { kind: 'day', start_date: '2026-12-07' },
      ],
    });
    expect(markDates('week', d)).toEqual({
      kept: new Set(['2026-12-07']),
      can: new Set(['2026-12-14']),
    });
  });
});

describe('a period that is not over', () => {
  const d = dates({
    days: ['2026-12-16', '2026-12-17'],
    weeks: ['2026-12-14'],
    months: ['2026-12-01'],
  });

  it('has no can-make mark: it is open, whatever its records', () => {
    expect(periodMark('day', '2026-12-17', d, NOW)).toBe('open');
    expect(periodMark('week', '2026-12-14', d, NOW)).toBe('open');
    expect(periodMark('month', '2026-12-01', d, NOW)).toBe('open');
  });

  it('a finished period with records still can be made', () => {
    expect(periodMark('day', '2026-12-16', d, NOW)).toBe('can');
  });

  it('a kept Reflection keeps its mark', () => {
    const kept = dates({ ...d, kept: [{ kind: 'day', start_date: '2026-12-17' }] });
    expect(periodMark('day', '2026-12-17', kept, NOW)).toBe('kept');
  });

  it('is left out of the picker marks', () => {
    expect(markDates('day', d, NOW).can).toEqual(new Set(['2026-12-16']));
    expect(markDates('month', d, NOW).can).toEqual(new Set());
  });
});

describe('a Week picker marks the whole row', () => {
  it('spreads each Week start over its seven days', () => {
    expect(weekRowDays(new Set(['2026-12-07']))).toEqual(
      new Set([
        '2026-12-07',
        '2026-12-08',
        '2026-12-09',
        '2026-12-10',
        '2026-12-11',
        '2026-12-12',
        '2026-12-13',
      ]),
    );
  });
});

describe('where a pickers arrows stop', () => {
  it('from the month of the earliest record to this month', () => {
    expect(pickerMonths('2026-10-18', NOW)).toEqual({ min: '2026-10', max: '2026-12' });
  });

  it('with no record at all, this month only', () => {
    expect(pickerMonths(null, NOW)).toEqual({ min: '2026-12', max: '2026-12' });
  });
});

describe('the periods a picker covers', () => {
  it('Days of the month', () => {
    const days = spanStarts('day', '2026-02', 'mon');
    expect(days).toHaveLength(28);
    expect(days[0]).toBe('2026-02-01');
  });

  it('Weeks the month owns', () => {
    expect(spanStarts('week', '2026-12', 'mon')).toEqual([
      '2026-11-30',
      '2026-12-07',
      '2026-12-14',
      '2026-12-21',
      '2026-12-28',
    ]);
  });

  it('the twelve Months of the year', () => {
    const months = spanStarts('month', '2026-12', 'mon');
    expect(months).toHaveLength(12);
    expect(months[0]).toBe('2026-01-01');
    expect(months[11]).toBe('2026-12-01');
  });
});

describe('what Make missing would make', () => {
  const d = dates({
    days: ['2026-12-10', '2026-12-14', '2026-12-16', '2026-12-17'],
    kept: [{ kind: 'day', start_date: '2026-12-14' }],
  });

  it('counts finished periods with records and no Reflection', () => {
    const starts = spanStarts('day', '2026-12', 'mon');
    expect(missingPeriods('day', starts, d, NOW)).toEqual(['2026-12-10', '2026-12-16']);
  });

  it('leaves out today, which is not over', () => {
    expect(missingPeriods('day', ['2026-12-17'], d, NOW)).toEqual([]);
  });

  it('leaves out yesterday in the small hours', () => {
    expect(missingPeriods('day', ['2026-12-16'], d, { ...NOW, hour: 0 })).toEqual([]);
  });

  it('a Week costs its own request and one for each Day it still needs', () => {
    const week = dates({ ...d, weeks: ['2026-12-07', '2026-12-14'] });
    const missing = missingPeriods('week', ['2026-12-07', '2026-12-14'], week, NOW);
    expect(missing).toEqual(['2026-12-07']);
    expect(requestEstimate('week', missing, week, NOW)).toBe(2);
  });

  it('a Month costs itself, its Weeks and their Days', () => {
    const month = dates({
      days: ['2026-11-02', '2026-11-03', '2026-11-10'],
      weeks: ['2026-11-02', '2026-11-09'],
      months: ['2026-11-01'],
    });
    expect(requestEstimate('month', ['2026-11-01'], month, NOW)).toBe(1 + 2 + 3);
  });

  it('a day alone is one request', () => {
    expect(requestEstimate('day', ['2026-12-10', '2026-12-16'], d, NOW)).toBe(2);
  });
});

describe('the footer', () => {
  it('names the shown month for Days and Weeks, the year for Months', () => {
    expect(footerLabel('day', 3, '2026-12')).toBe('Make 3 missing in December 2026');
    expect(footerLabel('week', 1, '2026-12')).toBe('Make 1 missing in December 2026');
    expect(footerLabel('month', 4, '2026-12')).toBe('Make 4 missing in 2026');
  });

  it('asks to confirm only above the limit', () => {
    expect(CONFIRM_ABOVE).toBe(40);
    expect(needsConfirm(40)).toBe(false);
    expect(needsConfirm(41)).toBe(true);
  });
});

describe('the records a view reads', () => {
  it('a Day reads itself, a Week its seven days', () => {
    expect(viewSpan('day', '2026-12-16')).toEqual(['2026-12-16', '2026-12-16']);
    expect(viewSpan('week', '2026-12-14')).toEqual(['2026-12-14', '2026-12-20']);
  });

  it('a Month reads six days either side, for the Weeks that reach over its ends', () => {
    expect(viewSpan('month', '2026-12-01')).toEqual(['2026-11-25', '2027-01-06']);
  });
});

describe('which periods the picker greys out', () => {
  const off = (
    kind: 'day' | 'week' | 'month',
    start: string,
    earliest: string | null = '2026-10-20',
  ) => periodDisabled(kind, start, earliest, NOW);

  it('a Day before the month of the earliest record, or after today', () => {
    expect(off('day', '2026-09-30')).toBe(true);
    expect(off('day', '2026-10-01')).toBe(false);
    expect(off('day', '2026-12-17')).toBe(false);
    expect(off('day', '2026-12-18')).toBe(true);
  });

  it('a Week that ends before that month, or starts after the current Week', () => {
    expect(off('week', '2026-09-21')).toBe(true);
    expect(off('week', '2026-09-28')).toBe(false);
    expect(off('week', '2026-12-14')).toBe(false);
    expect(off('week', '2026-12-21')).toBe(true);
  });

  it('a Month before the earliest month or after this one', () => {
    expect(off('month', '2026-09-01')).toBe(true);
    expect(off('month', '2026-10-01')).toBe(false);
    expect(off('month', '2026-12-01')).toBe(false);
    expect(off('month', '2027-01-01')).toBe(true);
  });

  it('with no records at all only this month is open', () => {
    expect(off('day', '2026-11-30', null)).toBe(true);
    expect(off('day', '2026-12-16', null)).toBe(false);
    expect(off('month', '2026-12-01', null)).toBe(false);
  });
});
