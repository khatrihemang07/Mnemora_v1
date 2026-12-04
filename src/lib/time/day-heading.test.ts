import { describe, expect, it } from 'vitest';
import { dayHeading, dayHue } from './day-heading';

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
  it('treats a future day like any other date', () => {
    expect(dayHeading('2026-10-21', '2026-10-20').badge).toBeNull();
    expect(dayHeading('2027-01-02', '2026-10-20').year).toBe('2027');
  });
});

describe('dayHue', () => {
  it('gives Today and Yesterday their own colour and every other day the Journal hue', () => {
    expect(dayHue('2026-10-24', '2026-10-24')).toBe('--day-today');
    expect(dayHue('2026-10-23', '2026-10-24')).toBe('--day-yesterday');
    expect(dayHue('2026-10-22', '2026-10-24')).toBe('--hue-journal');
    expect(dayHue('2026-10-25', '2026-10-24')).toBe('--hue-journal');
  });
});
