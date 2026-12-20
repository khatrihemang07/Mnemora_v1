import { addDays } from '../../lib/ui/calendar';

export interface SmartDay {
  label: 'Today' | 'Tomorrow';
  date: string;
}

/** The day a row's quick-day button and T move a Task to: Tomorrow when it is due today, else Today. */
export function smartDay(due: string | null, today: string): SmartDay {
  return due === today
    ? { label: 'Tomorrow', date: addDays(today, 1) }
    : { label: 'Today', date: today };
}
