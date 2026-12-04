import { describe, expect, it } from 'vitest';
import { dayHeading, dayHue, dayLabel } from './day-heading';

describe('dayHeading', () => {
  it('splits the date, the year and the badge', () => {
    expect(dayHeading('2026-10-20', '2026-10-20')).toEqual({
      title: 'Tuesday, 20 October',
      year: null,
      badge: 'Today',
    });
    expect(dayHeading('2026-10-19', '2026-10-20').badge).toBe('Yesterday');
    expect(dayHeading('2026-10-18', '2026-10-20').badge).toBeNull();
  });
  it('keeps the real date on a badged day and finds Yesterday across a month or year', () => {
    expect(dayHeading('2026-09-30', '2026-10-01').badge).toBe('Yesterday');
    expect(dayHeading('2025-12-31', '2026-01-01')).toEqual({
      title: 'Wednesday, 31 December',
      year: '2025',
      badge: 'Yesterday',
    });
  });
  it('badges the day after today Tomorrow, across a month or year too', () => {
    expect(dayHeading('2026-10-21', '2026-10-20').badge).toBe('Tomorrow');
    expect(dayHeading('2026-11-01', '2026-10-31').badge).toBe('Tomorrow');
    expect(dayHeading('2027-01-01', '2026-12-31')).toEqual({
      title: 'Friday, 1 January',
      year: '2027',
      badge: 'Tomorrow',
    });
  });
  it('treats any later future day like any other date', () => {
    expect(dayHeading('2026-10-22', '2026-10-20').badge).toBeNull();
    expect(dayHeading('2027-01-02', '2026-10-20').year).toBe('2027');
  });
});

describe('dayHue', () => {
  it('gives Today and Yesterday their own colour and every other day the Journal hue', () => {
    expect(dayHue('2026-10-24', '2026-10-24')).toBe('--day-today');
    expect(dayHue('2026-10-23', '2026-10-24')).toBe('--day-yesterday');
    expect(dayHue('2026-10-22', '2026-10-24')).toBe('--hue-journal');
    expect(dayHue('2026-10-25', '2026-10-24')).toBe('--hue-journal');
    expect(dayHue('2026-10-26', '2026-10-24')).toBe('--hue-journal');
  });
});

describe('dayLabel', () => {
  it('is the real date, with no badge or year', () => {
    expect(dayLabel('2026-10-20', '2026-10-20')).toBe('Tuesday, 20 October');
    expect(dayLabel('2025-10-20', '2026-10-20')).toBe('Monday, 20 October');
  });
});
