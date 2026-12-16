import { describe, expect, it } from 'vitest';
import {
  canStepForward,
  isFinished,
  parseReflectionId,
  periodEnd,
  periodLabel,
  periodStartOf,
  reflectionId,
  stepPeriod,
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

describe('a finished period', () => {
  it('ended before today', () => {
    expect(isFinished('day', '2026-12-15', '2026-12-16')).toBe(true);
    expect(isFinished('day', '2026-12-16', '2026-12-16')).toBe(false);
    expect(isFinished('week', '2026-12-14', '2026-12-16')).toBe(false);
    expect(isFinished('week', '2026-12-07', '2026-12-16')).toBe(true);
    expect(isFinished('month', '2026-11-01', '2026-12-16')).toBe(true);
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
