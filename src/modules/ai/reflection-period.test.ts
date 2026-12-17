import { describe, expect, it } from 'vitest';
import {
  canStepBack,
  canStepForward,
  carryPeriod,
  daysOfWeek,
  isFinished,
  lastFinishedDay,
  parseReflectionId,
  periodEnd,
  periodLabel,
  periodStartOf,
  reflectionId,
  resolveView,
  spellsView,
  stepPeriod,
  weekOfLabel,
  weeksOfMonth,
} from './reflection-period';

describe('a Reflection id', () => {
  it('is made from its kind and first day, and read back', () => {
    expect(reflectionId('day', '2026-12-15')).toBe('reflection:day:2026-12-15');
    expect(parseReflectionId('reflection:week:2026-12-14')).toEqual({
      kind: 'week',
      start: '2026-12-14',
    });
  });

  it('is refused when it is not one', () => {
    expect(parseReflectionId('reflection:year:2026-01-01')).toBeNull();
    expect(parseReflectionId('reflection:day:15-12-2026')).toBeNull();
    expect(parseReflectionId('conversation-1')).toBeNull();
    expect(parseReflectionId('reflection:day:2026-02-31')).toBeNull();
  });
});

describe('where a period starts and ends', () => {
  it('a Day is itself', () => {
    expect(periodStartOf('day', '2026-12-16', 'mon')).toBe('2026-12-16');
    expect(periodEnd('day', '2026-12-16')).toBe('2026-12-16');
  });

  it('a Week starts on the week-start day', () => {
    expect(periodStartOf('week', '2026-12-16', 'mon')).toBe('2026-12-14');
    expect(periodStartOf('week', '2026-12-16', 'sun')).toBe('2026-12-13');
    expect(periodStartOf('week', '2026-12-13', 'mon')).toBe('2026-12-07');
    expect(periodEnd('week', '2026-12-14')).toBe('2026-12-20');
  });

  it('a Month runs from its first to its last day', () => {
    expect(periodStartOf('month', '2026-12-16', 'mon')).toBe('2026-12-01');
    expect(periodEnd('month', '2026-02-01')).toBe('2026-02-28');
    expect(periodEnd('month', '2028-02-01')).toBe('2028-02-29');
  });
});

describe('the period pager', () => {
  it('steps a Day by a day, across a month and a year', () => {
    expect(stepPeriod('day', '2026-12-01', -1)).toBe('2026-11-30');
    expect(stepPeriod('day', '2026-12-31', 1)).toBe('2027-01-01');
  });

  it('steps a Week by seven days', () => {
    expect(stepPeriod('week', '2026-12-14', -1)).toBe('2026-12-07');
    expect(stepPeriod('week', '2026-12-28', 1)).toBe('2027-01-04');
  });

  it('steps a Month by a month', () => {
    expect(stepPeriod('month', '2026-01-01', -1)).toBe('2025-12-01');
    expect(stepPeriod('month', '2026-12-01', 1)).toBe('2027-01-01');
  });

  it('goes forward only as far as the period that holds today', () => {
    expect(canStepForward('day', '2026-12-15', '2026-12-16', 'mon')).toBe(true);
    expect(canStepForward('day', '2026-12-16', '2026-12-16', 'mon')).toBe(false);
    expect(canStepForward('week', '2026-12-07', '2026-12-16', 'mon')).toBe(true);
    expect(canStepForward('week', '2026-12-14', '2026-12-16', 'mon')).toBe(false);
    expect(canStepForward('month', '2026-12-01', '2026-12-16', 'mon')).toBe(false);
  });
});

describe('period labels', () => {
  it('a Day names its weekday', () => {
    expect(periodLabel('day', '2026-12-15')).toBe('Tue 15 Dec');
  });

  it('a Week gives its first and last day, once for a shared month', () => {
    expect(periodLabel('week', '2026-12-07')).toBe('7–13 Dec');
    expect(periodLabel('week', '2026-12-28')).toBe('28 Dec – 3 Jan');
  });

  it('a Month gives its name and year', () => {
    expect(periodLabel('month', '2026-11-01')).toBe('November 2026');
  });
});

describe('switching kind carries the date', () => {
  it('Day 9 Dec is in the Week of 7 Dec and in December', () => {
    expect(periodStartOf('week', '2026-12-09', 'mon')).toBe('2026-12-07');
    expect(periodStartOf('month', '2026-12-09', 'mon')).toBe('2026-12-01');
  });

  it('a Week or Month goes back to its first day as a Day', () => {
    expect(periodStartOf('day', '2026-12-07', 'mon')).toBe('2026-12-07');
    expect(periodStartOf('week', '2026-12-01', 'mon')).toBe('2026-11-30');
  });
});

describe('carryPeriod: the period of another kind a switch lands on', () => {
  it('a Week goes to the Month that owns it (the one holding most of its days)', () => {
    expect(carryPeriod('week', '2026-11-30', 'month', 'mon')).toBe('2026-12-01');
    expect(carryPeriod('week', '2026-10-26', 'month', 'mon')).toBe('2026-10-01');
    expect(carryPeriod('week', '2026-12-13', 'month', 'sun')).toBe('2026-12-01');
  });

  it('Month December to Week to Month comes back to December', () => {
    const week = carryPeriod('month', '2026-12-01', 'week', 'mon');
    expect(week).toBe('2026-11-30');
    expect(carryPeriod('week', week, 'month', 'mon')).toBe('2026-12-01');
  });

  it('a Month goes to the first Week it owns, not one that belongs to the month before', () => {
    expect(carryPeriod('month', '2026-11-01', 'week', 'mon')).toBe('2026-11-02');
  });

  it('a Week goes to its first day inside its Month, so the Day stays in that Month', () => {
    expect(carryPeriod('week', '2026-11-30', 'day', 'mon')).toBe('2026-12-01');
    expect(carryPeriod('week', '2026-12-07', 'day', 'mon')).toBe('2026-12-07');
    expect(carryPeriod('week', '2026-10-26', 'day', 'mon')).toBe('2026-10-26');
  });

  it('a Day goes to the Week and Month holding it; a Month to its first Day', () => {
    expect(carryPeriod('day', '2026-12-09', 'week', 'mon')).toBe('2026-12-07');
    expect(carryPeriod('day', '2026-12-01', 'month', 'mon')).toBe('2026-12-01');
    expect(carryPeriod('month', '2026-12-01', 'day', 'mon')).toBe('2026-12-01');
  });
});

describe('a period is finished at 01:00 after its last day', () => {
  it('yesterday is finished from 01:00 today, not before', () => {
    expect(isFinished('day', '2026-12-16', '2026-12-17', 0)).toBe(false);
    expect(isFinished('day', '2026-12-16', '2026-12-17', 1)).toBe(true);
  });

  it('today is never finished; two days ago always is', () => {
    expect(isFinished('day', '2026-12-17', '2026-12-17', 23)).toBe(false);
    expect(isFinished('day', '2026-12-15', '2026-12-17', 0)).toBe(true);
  });

  it('a Week ends after its Sunday, a Month after its last day', () => {
    expect(isFinished('week', '2026-12-07', '2026-12-14', 0)).toBe(false);
    expect(isFinished('week', '2026-12-07', '2026-12-14', 1)).toBe(true);
    expect(isFinished('month', '2026-11-01', '2026-12-01', 3)).toBe(true);
    expect(isFinished('month', '2026-12-01', '2026-12-31', 3)).toBe(false);
  });

  it('the last finished Day is yesterday, or the day before in the small hours', () => {
    expect(lastFinishedDay('2026-12-17', 9)).toBe('2026-12-16');
    expect(lastFinishedDay('2026-12-17', 0)).toBe('2026-12-15');
  });
});

describe('the view the URL asks for', () => {
  const now = { today: '2026-12-17', hour: 9, weekStart: 'mon' as const };

  it('opens on the Day tab at the last finished Day', () => {
    expect(resolveView(null, null, now)).toEqual({ kind: 'day', start: '2026-12-16' });
  });

  it('snaps a date to the first day of its period', () => {
    expect(resolveView('week', '2026-12-09', now)).toEqual({ kind: 'week', start: '2026-12-07' });
    expect(resolveView('month', '2026-11-20', now)).toEqual({ kind: 'month', start: '2026-11-01' });
  });

  it('falls back for a kind or date that is not one', () => {
    expect(resolveView('year', 'x', now)).toEqual({ kind: 'day', start: '2026-12-16' });
    expect(resolveView('week', '2026-02-31', now)).toEqual({ kind: 'week', start: '2026-12-14' });
  });

  it('never goes past the current period', () => {
    expect(resolveView('day', '2027-01-05', now)).toEqual({ kind: 'day', start: '2026-12-17' });
    expect(resolveView('month', '2027-03-01', now)).toEqual({ kind: 'month', start: '2026-12-01' });
  });
});

describe('an address that spells its view', () => {
  const view = { kind: 'day' as const, start: '2026-12-16' };

  it('is one with both parts right', () => {
    expect(spellsView('day', '2026-12-16', view)).toBe(true);
  });

  it('is not one when the landing address has no parts, or a date that snaps', () => {
    expect(spellsView(null, null, view)).toBe(false);
    expect(spellsView('day', null, view)).toBe(false);
    expect(spellsView('week', '2026-12-16', { kind: 'week', start: '2026-12-14' })).toBe(false);
  });
});

describe('the back limit is the month of the earliest record', () => {
  it('a Day may step back to the first of that month, not before', () => {
    expect(canStepBack('day', '2026-10-02', '2026-10-20')).toBe(true);
    expect(canStepBack('day', '2026-10-01', '2026-10-20')).toBe(false);
  });

  it('a Week that reaches into that month may be stepped to', () => {
    expect(canStepBack('week', '2026-10-05', '2026-10-20')).toBe(true);
    expect(canStepBack('week', '2026-10-26', '2026-10-20')).toBe(true);
    expect(canStepBack('week', '2026-10-12', '2026-10-20')).toBe(true);
    expect(canStepBack('week', '2026-09-28', '2026-10-20')).toBe(false);
  });

  it('a Month steps back to the earliest month', () => {
    expect(canStepBack('month', '2026-11-01', '2026-10-20')).toBe(true);
    expect(canStepBack('month', '2026-10-01', '2026-10-20')).toBe(false);
  });

  it('with no records at all there is nowhere to go back to', () => {
    expect(canStepBack('day', '2026-12-01', null)).toBe(false);
  });
});

describe('the parts of a period', () => {
  it('a Week has its seven Days', () => {
    expect(daysOfWeek('2026-12-14')).toEqual([
      '2026-12-14',
      '2026-12-15',
      '2026-12-16',
      '2026-12-17',
      '2026-12-18',
      '2026-12-19',
      '2026-12-20',
    ]);
  });

  it('a Month owns the Weeks whose fourth day is in it', () => {
    expect(weeksOfMonth('2026-12-01', 'mon')).toEqual([
      '2026-11-30',
      '2026-12-07',
      '2026-12-14',
      '2026-12-21',
      '2026-12-28',
    ]);
  });

  it('names the Week a Day is in', () => {
    expect(weekOfLabel('2026-12-14')).toBe('Week of 14 Dec');
  });
});
