import { describe, expect, it } from 'vitest';
import { gridWeeks, monthAtRow, monthLabel, revealRow, rowAtScroll, rowOf } from './week-grid';

describe('gridWeeks', () => {
  it('lists the week starts from the week of `from` to the week of `to`', () => {
    // Mon 14 Dec 2026 to Sun 3 Jan 2027: three weeks.
    expect(gridWeeks('2026-12-14', '2027-01-03', 'mon')).toEqual([
      '2026-12-14',
      '2026-12-21',
      '2026-12-28',
    ]);
  });

  it('starts on the week start Setting', () => {
    expect(gridWeeks('2026-12-14', '2026-12-20', 'sun')).toEqual(['2026-12-13', '2026-12-20']);
  });

  it('holds one week when from and to share it', () => {
    expect(gridWeeks('2026-12-15', '2026-12-15', 'mon')).toEqual(['2026-12-14']);
  });
});

describe('rowOf', () => {
  const weeks = gridWeeks('2026-12-14', '2027-02-28', 'mon');
  it('finds the row that holds a date', () => {
    expect(rowOf(weeks, '2026-12-14')).toBe(0);
    expect(rowOf(weeks, '2026-12-20')).toBe(0);
    expect(rowOf(weeks, '2027-01-11')).toBe(4);
  });
  it('clamps to the ends', () => {
    expect(rowOf(weeks, '2026-01-01')).toBe(0);
    expect(rowOf(weeks, '2030-01-01')).toBe(weeks.length - 1);
  });
});

describe('rowAtScroll', () => {
  it('is the row at the top edge, never outside the grid', () => {
    expect(rowAtScroll(0, 42, 10)).toBe(0);
    expect(rowAtScroll(41, 42, 10)).toBe(0);
    expect(rowAtScroll(42, 42, 10)).toBe(1);
    expect(rowAtScroll(-30, 42, 10)).toBe(0);
    expect(rowAtScroll(99999, 42, 10)).toBe(9);
  });
});

describe('monthAtRow', () => {
  it('names the month of the first day of the row at the top', () => {
    const weeks = gridWeeks('2026-12-14', '2027-02-28', 'mon');
    expect(monthAtRow(weeks, 0)).toBe('2026-12');
    expect(monthAtRow(weeks, 2)).toBe('2026-12'); // Mon 28 Dec, with 1 Jan in the same row
    expect(monthAtRow(weeks, 3)).toBe('2027-01');
  });
});

describe('monthLabel', () => {
  it('writes the month and year', () => {
    expect(monthLabel('2026-12')).toBe('December 2026');
    expect(monthLabel('2027-01-05')).toBe('January 2027');
  });
});

describe('revealRow', () => {
  const weeks = gridWeeks('2026-12-14', '2027-06-30', 'mon');
  it('opens on the row holding the first of the shown month, so the month starts at the top', () => {
    expect(weeks[revealRow(weeks, '2027-02-05')]).toBe('2027-02-01'); // Mon 1 Feb
    expect(weeks[revealRow(weeks, '2027-03-10')]).toBe('2027-03-01'); // Mon 1 Mar
  });
  it('opens on this week for a day in the current month, so today is in view', () => {
    expect(revealRow(weeks, '2026-12-25')).toBe(0);
    expect(revealRow(weeks, '2026-12-14')).toBe(0);
  });
});
