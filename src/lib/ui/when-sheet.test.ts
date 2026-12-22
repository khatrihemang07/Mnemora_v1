import { describe, expect, it } from 'vitest';
import {
  appliesAtOnce,
  countsRange,
  dateOpenHeight,
  dayMonth,
  endlessMonths,
  fieldText,
  infoLine,
  monthAt,
  monthsToShow,
  monthTitle,
  moreMonths,
  openingDraft,
  openWeekIndex,
  phoneQuickRows,
  pickText,
  savesPick,
} from './when-sheet';

// 11 December 2026 is a Friday.
const TODAY = '2026-12-11';

describe('phoneQuickRows', () => {
  // 9 December 2026 is a Wednesday.
  const WED = '2026-12-09';
  const keys = (picked: string | null, hadDate = true, today = WED) =>
    phoneQuickRows({ today, weekStart: 'mon', picked, hadDate, allowClear: true }).map(
      (r) => r.key,
    );

  it('offers the four days and No date when the Task has a date', () => {
    expect(keys('2026-12-30')).toEqual(['today', 'tomorrow', 'weekend', 'next_week', 'none']);
  });

  it('hides the row that matches the pick', () => {
    expect(keys(WED)).toEqual(['tomorrow', 'weekend', 'next_week', 'none']);
    expect(keys('2026-12-10')).toEqual(['today', 'weekend', 'next_week', 'none']);
  });

  it('hides Weekend when it is Tomorrow (a Friday) or Today (a Saturday)', () => {
    expect(keys(null, false, TODAY)).toEqual(['today', 'tomorrow', 'next_week']);
    expect(keys(null, false, '2026-12-12')).toEqual(['today', 'tomorrow', 'next_week']);
  });

  it('shows No date only for a Task that has a date, and only when clearing is allowed', () => {
    expect(keys('2026-12-30', false)).not.toContain('none');
    const noClear = phoneQuickRows({
      today: WED,
      weekStart: 'mon',
      picked: null,
      hadDate: true,
      allowClear: false,
    });
    expect(noClear.map((r) => r.key)).not.toContain('none');
  });

  it('offers No date when asked to, even for a pick that had no date', () => {
    const rows = phoneQuickRows({
      today: WED,
      weekStart: 'mon',
      picked: WED,
      hadDate: false,
      allowClear: true,
      alwaysClear: true,
    });
    expect(rows.map((r) => r.key)).toContain('none');
    const noClear = phoneQuickRows({
      today: WED,
      weekStart: 'mon',
      picked: WED,
      hadDate: false,
      allowClear: false,
      alwaysClear: true,
    });
    expect(noClear.map((r) => r.key)).not.toContain('none');
  });

  it('offers every row, No date last, when Reschedule opens with nothing picked', () => {
    const rows = phoneQuickRows({
      today: WED,
      weekStart: 'mon',
      picked: null,
      hadDate: false,
      allowClear: true,
      alwaysClear: true,
    });
    expect(rows.map((r) => r.key)).toEqual(['today', 'tomorrow', 'weekend', 'next_week', 'none']);
  });

  it('shows the weekday on the right', () => {
    const rows = phoneQuickRows({
      today: WED,
      weekStart: 'mon',
      picked: null,
      hadDate: false,
      allowClear: true,
    });
    expect(rows.find((r) => r.key === 'next_week')).toMatchObject({
      date: '2026-12-14',
      hint: 'Mon',
    });
    expect(rows.find((r) => r.key === 'weekend')).toMatchObject({
      date: '2026-12-12',
      hint: 'Sat',
    });
  });
});

describe('endlessMonths', () => {
  const months = endlessMonths(TODAY, 'mon', 3);

  it('starts at the current week and leaves past days blank', () => {
    expect(months[0]?.title).toBe('December 2026');
    expect(months[0]?.weeks[0]).toEqual([
      null,
      null,
      null,
      null,
      '2026-12-11',
      '2026-12-12',
      '2026-12-13',
    ]);
  });

  it('puts each day in its own month only', () => {
    expect(months).toHaveLength(3);
    expect(months[1]?.title).toBe('January 2027');
    expect(months[1]?.weeks[0]).toEqual([
      null,
      null,
      null,
      null,
      '2027-01-01',
      '2027-01-02',
      '2027-01-03',
    ]);
    expect(months[0]?.weeks.at(-1)).toEqual([
      '2026-12-28',
      '2026-12-29',
      '2026-12-30',
      '2026-12-31',
      null,
      null,
      null,
    ]);
  });

  it('starts the week on Sunday when asked', () => {
    expect(endlessMonths(TODAY, 'sun', 1)[0]?.weeks[0]).toEqual([
      null,
      null,
      null,
      null,
      null,
      '2026-12-11',
      '2026-12-12',
    ]);
  });
});

describe('monthTitle', () => {
  it('names the month and year', () => {
    expect(monthTitle('2027-01')).toBe('January 2027');
  });
});

describe('infoLine', () => {
  it('names the day and counts its Tasks', () => {
    expect(infoLine('2026-12-11', TODAY, 3)).toBe('Fri 11 Dec · 3 tasks');
    expect(infoLine('2026-12-11', TODAY, 1)).toBe('Fri 11 Dec · 1 task');
    expect(infoLine('2026-12-11', TODAY, 0)).toBe('Fri 11 Dec · No tasks');
  });

  it('names only the day for a past date, whose Tasks are not counted', () => {
    expect(infoLine('2026-12-09', TODAY, 0)).toBe('Wed 9 Dec');
  });

  it('says No date with none', () => {
    expect(infoLine(null, TODAY, 0)).toBe('No date');
  });
});

describe('pickText', () => {
  const base = { date: '2026-12-12', time: null, repeat: null };
  it('shows the day as "12 Dec"', () => {
    expect(pickText(base, TODAY, '24h')).toBe('12 Dec');
  });
  it('adds the Repeat and the time', () => {
    const rule = { freq: 'week' as const, every: 1, days: null, mode: 'fixed' as const };
    expect(pickText({ ...base, repeat: rule, time: '09:30' }, TODAY, '24h')).toBe(
      '12 Dec, every Sat at 09:30',
    );
    expect(pickText({ ...base, time: '21:30' }, TODAY, '12h')).toBe('12 Dec at 9:30 PM');
  });
  it('is empty with no date', () => {
    expect(pickText({ date: null, time: null, repeat: null }, TODAY, '24h')).toBe('');
  });
});

describe('openWeekIndex', () => {
  // Rows of real dates, as the calendar draws them: week 0 is the current week.
  const weeks = [
    ['2026-12-11', '2026-12-12', '2026-12-13'],
    [
      '2026-12-14',
      '2026-12-15',
      '2026-12-16',
      '2026-12-17',
      '2026-12-18',
      '2026-12-19',
      '2026-12-20',
    ],
    [
      '2026-12-21',
      '2026-12-22',
      '2026-12-23',
      '2026-12-24',
      '2026-12-25',
      '2026-12-26',
      '2026-12-27',
    ],
    ['2026-12-28', '2026-12-29', '2026-12-30', '2026-12-31'],
    [
      '2027-01-04',
      '2027-01-05',
      '2027-01-06',
      '2027-01-07',
      '2027-01-08',
      '2027-01-09',
      '2027-01-10',
    ],
  ];

  it('is the second week with no Repeat', () => {
    expect(openWeekIndex(weeks, [])).toBe(1);
  });

  it('is the week holding the second ring', () => {
    expect(openWeekIndex(weeks, ['2026-12-18', '2026-12-25', '2027-01-01'])).toBe(2);
    expect(openWeekIndex(weeks, ['2026-12-18', '2027-01-08'])).toBe(4);
  });

  it('never goes before the second week', () => {
    expect(openWeekIndex(weeks, ['2026-12-12', '2026-12-13'])).toBe(1);
  });

  it('uses the only ring there is', () => {
    expect(openWeekIndex(weeks, ['2026-12-28'])).toBe(3);
  });

  it('stays inside the weeks that exist and ignores a ring that is not drawn', () => {
    expect(openWeekIndex(weeks, ['2026-12-18', '2030-01-01'])).toBe(1);
    expect(openWeekIndex([weeks[0] ?? []], [])).toBe(0);
  });
});

describe('dateOpenHeight', () => {
  const sheet = { viewportH: 800, panelTop: 100, scrollTop: 0, rowBottom: 600, footerH: 150 };

  it('reaches the week plus the footer and a little air', () => {
    expect(dateOpenHeight(sheet)).toBe(656);
  });

  it('is the same however far the sheet is scrolled when it measures again', () => {
    expect(dateOpenHeight({ ...sheet, panelTop: 32, rowBottom: -68, scrollTop: 600 })).toBe(656);
  });

  it('is capped at 90% of the screen', () => {
    expect(dateOpenHeight({ ...sheet, rowBottom: 1000 })).toBe(720);
  });
});

describe('countsRange', () => {
  it('runs from today to the end of a six-month block', () => {
    expect(countsRange(TODAY, 3)).toEqual({ from: TODAY, to: '2027-05-31' });
    expect(countsRange(TODAY, 6)).toEqual({ from: TODAY, to: '2027-05-31' });
    expect(countsRange(TODAY, 7)).toEqual({ from: TODAY, to: '2027-11-30' });
  });
});

describe('the field of a Reschedule that picked No date', () => {
  const none = { date: null, time: null, repeat: null };
  it('reads No date once chosen, and stays empty (its hint) when nothing was picked', () => {
    expect(fieldText(none, TODAY, '24h', true)).toBe('No date');
    expect(fieldText(none, TODAY, '24h', false)).toBe('');
    expect(fieldText({ ...none, date: '2026-12-14' }, TODAY, '24h', true)).toBe('14 Dec');
  });
});

describe('Reschedule opening and saving', () => {
  const none = { date: null, time: null, repeat: null };

  it('opens on the value, or Today when nothing is set, except in Reschedule mode', () => {
    expect(openingDraft(none, TODAY, false).date).toBe(TODAY);
    expect(openingDraft({ ...none, date: '2026-12-20' }, TODAY, false).date).toBe('2026-12-20');
    expect(openingDraft(none, TODAY, true)).toEqual(none);
  });

  it('saves nothing in Reschedule mode until a day, or No date, was chosen', () => {
    expect(savesPick(none, true, false)).toBe(false);
    expect(savesPick(none, true, true)).toBe(true);
    expect(savesPick({ ...none, date: TODAY }, true, false)).toBe(true);
    expect(savesPick(none, false, false)).toBe(true);
  });
});

describe('appliesAtOnce', () => {
  it('applies a quick day at once only where asked', () => {
    expect(appliesAtOnce(true, { date: '2026-12-19' })).toBe(true);
    expect(appliesAtOnce(false, { date: '2026-12-19' })).toBe(false);
  });
  it('leaves No date to Save', () => {
    expect(appliesAtOnce(true, { date: null })).toBe(false);
  });
});

describe('the popover’s field and months', () => {
  it('names a date by day and month, with the year when it is not this one', () => {
    expect(dayMonth('2026-12-22', '2026-12-21')).toBe('22 Dec');
    expect(dayMonth('2027-01-02', '2026-12-21')).toBe('2 Jan 2027');
  });

  it('draws enough months to reach the date, and one past it', () => {
    expect(monthsToShow('2026-12-21', null)).toBe(3);
    expect(monthsToShow('2026-12-21', '2027-01-02')).toBe(3);
    expect(monthsToShow('2026-12-21', '2027-06-01')).toBe(8);
    expect(monthsToShow('2026-12-21', '2026-01-01')).toBe(3);
  });
});

describe('the popover’s endless months', () => {
  it('stops growing at two years, but never shrinks below a date picked further out', () => {
    expect(moreMonths(3)).toBe(6);
    expect(moreMonths(23)).toBe(24);
    expect(moreMonths(24)).toBe(24);
    expect(moreMonths(40)).toBe(40);
  });

  it('finds the month at the top by reading only the ones it passes', () => {
    const read: number[] = [];
    const offset = (i: number) => {
      read.push(i);
      return i * 200;
    };
    expect(monthAt(0, 24, 0, offset)).toBe(0);
    expect(monthAt(2010, 24, 9, offset)).toBe(10);
    expect(monthAt(1790, 24, 10, offset)).toBe(8);
    expect(monthAt(99_999, 24, 22, offset)).toBe(23);
    read.length = 0;
    expect(monthAt(2010, 24, 10, offset)).toBe(10);
    expect(new Set(read).size).toBeLessThanOrEqual(2);
  });
});
