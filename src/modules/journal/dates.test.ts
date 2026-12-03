import { describe, expect, it } from 'vitest';
import {
  chipLabel,
  dayHue,
  dayLabel,
  editedLabel,
  fullWritten,
  hopPlan,
  jumpPill,
  localDateString,
  monthLabel,
  pageHeading,
  pageSummary,
  writtenDateLabel,
  writtenTime,
} from './dates';

describe('localDateString', () => {
  it('uses the local calendar and pads', () => {
    expect(localDateString(new Date(2026, 0, 5, 23, 59))).toBe('2026-01-05');
    expect(localDateString(new Date(2026, 9, 20, 0, 0))).toBe('2026-10-20');
  });
});

describe('writtenTime', () => {
  const at = Date.UTC(2026, 9, 20, 16, 30);
  it('shows the wall clock of the written zone, whatever the viewer zone', () => {
    expect(writtenTime(at, 330, '24h')).toBe('22:00'); // India
    expect(writtenTime(at, 60, '24h')).toBe('17:30');
    expect(writtenTime(at, -480, '24h')).toBe('08:30');
  });
  it('wraps past midnight and supports 12h', () => {
    expect(writtenTime(at, 450, '24h')).toBe('00:00');
    expect(writtenTime(at, 330, '12h')).toBe('10:00 PM');
    expect(writtenTime(at, 450, '12h')).toBe('12:00 AM');
  });
});

describe('pageHeading', () => {
  it('splits the date, the year and the badge', () => {
    expect(pageHeading('2026-10-20', '2026-10-20')).toEqual({
      title: 'Tuesday, 20 October',
      year: null,
      badge: 'Today',
    });
    expect(pageHeading('2026-10-19', '2026-10-20').badge).toBe('Yesterday');
    expect(pageHeading('2026-10-18', '2026-10-20').badge).toBeNull();
  });
  it('keeps the real date on a badged Page and finds Yesterday across a month or year', () => {
    expect(pageHeading('2026-09-30', '2026-10-01').badge).toBe('Yesterday');
    expect(pageHeading('2025-12-31', '2026-01-01')).toEqual({
      title: 'Wednesday, 31 December',
      year: '2025',
      badge: 'Yesterday',
    });
  });
  it('treats a future Page like any other date', () => {
    expect(pageHeading('2026-10-21', '2026-10-20').badge).toBeNull();
    expect(pageHeading('2027-01-02', '2026-10-20').year).toBe('2027');
  });
});

describe('writtenDateLabel', () => {
  const at = Date.UTC(2026, 9, 19, 3, 42); // 09:12 on Mon 19 Oct in India (+05:30)
  it('is null when written on the Page date, in the zone it was written', () => {
    expect(writtenDateLabel(at, 330, '2026-10-19')).toBeNull();
  });
  it('shows a short date when written on another day', () => {
    expect(writtenDateLabel(at, 330, '2026-10-16')).toBe('Mon 19 Oct');
  });
  it('uses the written zone, not the viewer zone, to find the day', () => {
    // 22:00 UTC on the 18th is already the 19th in India.
    const late = Date.UTC(2026, 9, 18, 22, 0);
    expect(writtenDateLabel(late, 330, '2026-10-19')).toBeNull();
    expect(writtenDateLabel(late, 0, '2026-10-19')).toBe('Sun 18 Oct');
  });
  it('adds the year when it differs from the Page year', () => {
    expect(writtenDateLabel(at, 330, '2025-12-30')).toBe('Mon 19 Oct 2026');
  });
});

describe('fullWritten', () => {
  const at = Date.UTC(2026, 9, 19, 3, 42);
  it('spells out the date, time and zone', () => {
    expect(fullWritten(at, 330, 'Asia/Kolkata', '24h')).toBe(
      'Written Monday, 19 October 2026 at 09:12 (Asia/Kolkata)',
    );
    expect(fullWritten(at, 330, 'Asia/Kolkata', '12h')).toBe(
      'Written Monday, 19 October 2026 at 9:12 AM (Asia/Kolkata)',
    );
  });
});

describe('editedLabel', () => {
  it('names the edit moment in the given offset', () => {
    const at = Date.UTC(2026, 9, 20, 8, 32);
    expect(editedLabel(at, 330, '24h')).toBe('Edited Tue 20 Oct, 14:02');
  });
});

describe('pageSummary', () => {
  it('handles singular and plural', () => {
    expect(pageSummary(1, 1)).toBe('1 entry · 1 word');
    expect(pageSummary(2, 40)).toBe('2 entries · 40 words');
    expect(pageSummary(1, 0)).toBe('1 entry · 0 words');
  });
});

describe('monthLabel', () => {
  it('is the uppercase-able month and year', () => {
    expect(monthLabel('2026-09-30')).toBe('September 2026');
  });
});

// jumpPill(scrollTop, viewportHeight, todayTop, todayEnd, upcomingTop, away): the view is 800 px
// tall; Today spans todayTop..todayEnd; upcomingTop is the first future Page's top (null: none).
describe('jumpPill: back to Today', () => {
  it('points down from the past, once more than a screen above Today', () => {
    expect(jumpPill(0, 800, 2000, 2400, null)).toEqual({ target: 'today', edge: 'bottom' });
    expect(jumpPill(1199, 800, 2000, 2400, null)).toEqual({ target: 'today', edge: 'bottom' });
    expect(jumpPill(1200, 800, 2000, 2400, null)).toBeNull();
  });
  it('points up from the future, once more than a screen past the END of Today', () => {
    expect(jumpPill(3201, 800, 600, 2400, 2400)).toEqual({ target: 'today', edge: 'top' });
    expect(jumpPill(3200, 800, 600, 2400, 2400)).toBeNull();
    expect(jumpPill(801, 800, 0, 0, null)).toEqual({ target: 'today', edge: 'top' });
  });
  it('stays hidden inside a tall Today, however far down its header is pinned', () => {
    expect(jumpPill(2000, 800, 600, 3000, null)).toBeNull();
    expect(jumpPill(2500, 800, 600, 3000, null)).toBeNull();
  });
  it('is hidden on Today itself when nothing waits below it', () => {
    expect(jumpPill(600, 800, 600, 900, null)).toBeNull();
    expect(jumpPill(0, 800, 0, 100, null)).toBeNull();
  });
});

describe('jumpPill: Upcoming', () => {
  const upcoming = { target: 'upcoming', edge: 'bottom' };
  it('shows while the first future Page is still below the bottom of the view', () => {
    expect(jumpPill(600, 800, 600, 1000, 2000)).toEqual(upcoming);
    expect(jumpPill(1200, 800, 600, 1000, 2000)).toEqual(upcoming); // its top is exactly the bottom edge
  });
  it('hides once that Page is on screen, even when it cannot scroll to the top', () => {
    expect(jumpPill(1201, 800, 600, 1000, 2000)).toBeNull();
    expect(jumpPill(1200, 800, 600, 1000, 1500)).toBeNull();
  });
  it('is absent with no future Pages', () => {
    expect(jumpPill(600, 800, 600, 1000, null)).toBeNull();
  });
});

describe('jumpPill: while the window is away from Today', () => {
  it('shows Today at once, pointing the way back, and never Upcoming', () => {
    expect(jumpPill(0, 800, 0, 0, 5000, 'past')).toEqual({ target: 'today', edge: 'bottom' });
    expect(jumpPill(0, 800, 0, 0, 5000, 'future')).toEqual({ target: 'today', edge: 'top' });
  });
});

describe('chipLabel and dayLabel', () => {
  const today = '2026-10-20';
  it('names Today and Yesterday, else the short date', () => {
    expect(chipLabel('2026-10-20', today)).toBe('Today');
    expect(chipLabel('2026-10-19', today)).toBe('Yesterday');
    expect(chipLabel('2026-10-15', today)).toBe('Thu 15 Oct');
    expect(chipLabel('2026-10-21', today)).toBe('Wed 21 Oct');
  });

  it('adds the year only outside the current year', () => {
    expect(chipLabel('2025-12-30', today)).toBe('Tue 30 Dec 2025');
    expect(dayLabel('2026-10-19', today)).toBe('Mon 19 Oct');
    expect(dayLabel('2027-01-01', today)).toBe('Fri 1 Jan 2027');
  });

  it('Yesterday works across a year boundary', () => {
    expect(chipLabel('2025-12-31', '2026-01-01')).toBe('Yesterday');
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

// hopPlan(scrollTop, viewportHeight, todayTop): a hop is far past 2 viewport heights (800 px here:
// 1600), and then jumps to one screen short of Today on the side it comes from.
describe('hopPlan', () => {
  it('glides a short hop (null pre-jump), from either side, up to exactly 2 screens', () => {
    expect(hopPlan(1400, 800, 2000, 2)).toEqual({ preJump: null });
    expect(hopPlan(400, 800, 2000, 2)).toEqual({ preJump: null }); // exactly 1600 away
    expect(hopPlan(3600, 800, 2000, 2)).toEqual({ preJump: null }); // exactly 1600 away
    expect(hopPlan(2000, 800, 2000, 2)).toEqual({ preJump: null });
  });
  it('jumps to one screen above Today when coming from the past', () => {
    expect(hopPlan(399, 800, 2000, 2)).toEqual({ preJump: 1200 });
    expect(hopPlan(0, 800, 9000, 2)).toEqual({ preJump: 8200 });
  });
  it('jumps to one screen below Today when coming from the future', () => {
    expect(hopPlan(3601, 800, 2000, 2)).toEqual({ preJump: 2800 });
    expect(hopPlan(9000, 800, 0, 2)).toEqual({ preJump: 800 });
  });
  it('never targets above the top of the list', () => {
    expect(hopPlan(3000, 800, 500, 2)).toEqual({ preJump: 1300 });
    expect(hopPlan(-1000, 800, 700, 2)).toEqual({ preJump: 0 });
  });
  it('does not plan a jump before the view has a height', () => {
    expect(hopPlan(0, 0, 5000, 2)).toEqual({ preJump: null });
  });
});
