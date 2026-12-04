import { addDays } from '../ui/calendar';

/** A calendar date has no zone: UTC on both ends keeps the viewer's zone from shifting it. */
export function dateParts(date: string) {
  const [y = 0, mo = 1, d = 1] = date.split('-').map(Number);
  const at = new Date(Date.UTC(y, mo - 1, d));
  const part = (opts: Intl.DateTimeFormatOptions) =>
    new Intl.DateTimeFormat('en-GB', { ...opts, timeZone: 'UTC' }).format(at);
  return { y, d, at, part };
}

/** The pieces of a day heading (`DayHeading`): date, year (other years only) and a badge. */
export interface DayHeadingParts {
  /** "Tuesday, 20 October": the real date, always. */
  title: string;
  /** Only for a day outside `today`'s year. */
  year: string | null;
  badge: 'Today' | 'Yesterday' | 'Tomorrow' | null;
}

/** The heading of a day on every screen that groups by day: the Journal, Todo, Activity and Sync. */
export function dayHeading(date: string, today: string): DayHeadingParts {
  const { y, d, part } = dateParts(date);
  const badge =
    date === today
      ? 'Today'
      : date === addDays(today, -1)
        ? 'Yesterday'
        : date === addDays(today, 1)
          ? 'Tomorrow'
          : null;
  return {
    title: `${part({ weekday: 'long' })}, ${d} ${part({ month: 'long' })}`,
    year: y === Number(today.slice(0, 4)) ? null : String(y),
    badge,
  };
}

/** A day's heading as a screen reader's section label: the real date ("Tuesday, 20 October"). */
export const dayLabel = (date: string, today: string): string => dayHeading(date, today).title;

/** The colour token for a day's badge or chip: Today and Yesterday each have their own, any other day (Tomorrow too) the Journal hue. */
export function dayHue(date: string, today: string): string {
  if (date === today) return '--day-today';
  if (date === addDays(today, -1)) return '--day-yesterday';
  return '--hue-journal';
}
