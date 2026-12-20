import { describe, expect, it } from 'vitest';
import { smartDay } from './smart-day';

const TODAY = '2026-10-21';

describe('smartDay', () => {
  it('a Task due today goes to tomorrow', () => {
    expect(smartDay(TODAY, TODAY)).toEqual({ label: 'Tomorrow', date: '2026-10-22' });
  });

  it.each([
    ['overdue', '2026-10-15'],
    ['tomorrow', '2026-10-22'],
    ['far ahead', '2027-01-03'],
    ['undated', null],
  ])('%s goes to today', (_name, due) => {
    expect(smartDay(due, TODAY)).toEqual({ label: 'Today', date: TODAY });
  });

  it('rolls over a month end', () => {
    expect(smartDay('2026-10-31', '2026-10-31').date).toBe('2026-11-01');
  });
});
