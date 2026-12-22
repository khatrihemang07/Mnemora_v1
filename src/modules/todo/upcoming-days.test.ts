import { describe, expect, it } from 'vitest';
import type { Task, TaskGroup } from '../../lib/ipc/bindings';
import {
  dayAtTop,
  extraToReach,
  horizonEnd,
  INITIAL_DAYS,
  lastPickable,
  MAX_DAYS,
  monthParts,
  upcomingAddLabel,
  upcomingAddShown,
  weekOffset,
  weekStep,
  withEmptyDays,
} from './upcoming-days';

const day = (date: string, n = 0): TaskGroup => ({
  key: { kind: 'day', date },
  adopt: [{ kind: 'day', date }],
  tasks: Array.from({ length: n }, (_, i) => ({ id: `${date}-${i}` }) as Task),
});
const overdue: TaskGroup = { key: { kind: 'overdue' }, adopt: [], tasks: [] };
const dates = (groups: TaskGroup[]) =>
  groups.map((g) => (g.key.kind === 'day' ? g.key.date : g.key.kind));

describe('withEmptyDays', () => {
  it('lists every day from today to the end, empty ones included, Overdue first', () => {
    const out = withEmptyDays([overdue, day('2026-12-16', 2)], '2026-12-14', '2026-12-17');
    expect(dates(out)).toEqual(['overdue', '2026-12-14', '2026-12-15', '2026-12-16', '2026-12-17']);
    expect(out[3]?.tasks).toHaveLength(2);
    expect(out[1]?.tasks).toEqual([]);
    expect(out[1]?.adopt).toEqual([{ kind: 'day', date: '2026-12-14' }]);
  });

  it('keeps a busy day past the end, so no Task is hidden', () => {
    const out = withEmptyDays([day('2027-03-01', 1)], '2026-12-14', '2026-12-15');
    expect(dates(out)).toEqual(['2026-12-14', '2026-12-15', '2027-03-01']);
  });
});

describe('the horizon', () => {
  it('starts INITIAL_DAYS after today and grows by what was asked, up to the cap', () => {
    expect(horizonEnd('2026-12-14', 0)).toBe('2027-02-12');
    expect(INITIAL_DAYS).toBe(60);
    expect(horizonEnd('2026-12-14', 30)).toBe('2027-03-14');
    expect(horizonEnd('2026-12-14', 100000)).toBe(lastPickable('2026-12-14'));
    expect(lastPickable('2026-12-14')).toBe('2028-12-12');
    expect(MAX_DAYS).toBe(730);
  });
});

describe('weekOffset', () => {
  it('counts weeks from the week of today, never negative', () => {
    expect(weekOffset('2026-12-14', '2026-12-14', 'mon')).toBe(0);
    expect(weekOffset('2026-12-14', '2026-12-20', 'mon')).toBe(0);
    expect(weekOffset('2026-12-14', '2026-12-21', 'mon')).toBe(1);
    expect(weekOffset('2026-12-16', '2027-01-11', 'mon')).toBe(4);
    expect(weekOffset('2026-12-14', '2026-12-01', 'mon')).toBe(0);
    expect(weekOffset('2026-12-14', '2026-12-20', 'sun')).toBe(1);
  });
});

describe('extraToReach', () => {
  it('keeps what is listed when the day is already well inside', () => {
    expect(extraToReach('2026-12-14', '2026-12-20', 0)).toBe(0);
  });
  it('grows in whole steps until at least a step lies beyond the day', () => {
    // 2027-01-30 is 47 days on; 47 + 30 beyond needs 77 - 60 = 17 extra, rounded up to a step.
    expect(extraToReach('2026-12-14', '2027-01-30', 0)).toBe(30);
    expect(extraToReach('2026-12-14', '2027-01-30', 60)).toBe(60);
  });
  it('never goes back, and stops at the cap', () => {
    expect(extraToReach('2026-12-14', '2026-12-15', 90)).toBe(90);
    expect(extraToReach('2026-12-14', '2028-12-12', 0)).toBeLessThanOrEqual(MAX_DAYS);
  });
});

describe('upcomingAddShown', () => {
  const empty = day('2026-12-22');
  const busy = day('2026-12-23', 2);
  it('shows the add row under every day on desktop, empty days too', () => {
    expect(upcomingAddShown(empty, null, false)).toBe(true);
    expect(upcomingAddShown(busy, null, false)).toBe(true);
  });
  it('keeps the phone rule: busy days and the picked day only', () => {
    expect(upcomingAddShown(empty, null, true)).toBe(false);
    expect(upcomingAddShown(empty, '2026-12-22', true)).toBe(true);
    expect(upcomingAddShown(busy, null, true)).toBe(true);
    expect(upcomingAddShown(overdue, null, true)).toBe(true);
  });
});

describe('upcomingAddLabel', () => {
  it('says "Add task" on desktop and "Add to this day" on a phone, for a day', () => {
    expect(upcomingAddLabel(day('2026-12-22'), false)).toBe('Add task');
    expect(upcomingAddLabel(day('2026-12-22'), true)).toBe('Add to this day');
  });
  it('leaves other groups to "New task"', () => {
    expect(upcomingAddLabel(overdue, true)).toBe('New task');
  });
});

describe('dayAtTop (the scroll-spy)', () => {
  // Section tops relative to the scroller, as they are after scrolling.
  const at = (tops: number[], line: number) =>
    dayAtTop(tops.length, (i) => tops[i] as number, line);

  it('is the last section that has reached the line under the pinned strip', () => {
    expect(at([-300, -100, 40, 180], 50)).toBe(2);
    expect(at([-300, -100, 60, 180], 50)).toBe(1);
  });

  it('counts a section resting exactly on the line', () => {
    expect(at([-100, 50], 50)).toBe(1);
  });

  it('is the first day while everything is still below the line (Overdue on top)', () => {
    expect(at([400, 500], 50)).toBe(0);
  });

  it('is nothing without sections', () => {
    expect(at([], 50)).toBeNull();
  });
});

describe('weekStep (the ‹ › of the segmented control)', () => {
  // 2026-12-21 is a Monday.
  const step = (selected: string | null, by: -1 | 1) =>
    weekStep('2026-12-23', selected, by, 'monday', '2027-01-06');

  it('has no ‹ on the current week', () => {
    expect(step('2026-12-27', -1)).toBeNull();
    expect(step(null, -1)).toBeNull();
  });

  it('goes to the first day of the neighbouring week', () => {
    expect(step('2026-12-24', 1)).toBe('2026-12-28');
    expect(step('2027-01-05', -1)).toBe('2026-12-28');
  });

  it('never goes before today', () => {
    expect(step('2026-12-30', -1)).toBe('2026-12-23');
  });

  it('has no › on the last week', () => {
    expect(step('2027-01-04', 1)).toBeNull();
  });
});

describe('monthParts', () => {
  it('splits the label so the month can be bold and the year regular', () => {
    expect(monthParts('2026-12-21')).toEqual({ month: 'December', year: '2026' });
    expect(monthParts('2027-01')).toEqual({ month: 'January', year: '2027' });
  });
});
