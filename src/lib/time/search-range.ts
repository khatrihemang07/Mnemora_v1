/** The date range a search is narrowed to (the Journal's search, Activity's search) and its presets. */
import { addDays, shiftMonthKeepingDay } from '../ui/calendar';

export type PresetId = 'week' | 'month' | 'year';

export const PRESETS: { id: PresetId; label: string }[] = [
  { id: 'week', label: 'Past week' },
  { id: 'month', label: 'Past month' },
  { id: 'year', label: 'Past year' },
];

/** A Page-date range, ends included; `preset` names it when it came from the menu. */
export interface SearchRange {
  from: string;
  to: string;
  preset: PresetId | null;
}

/** The same calendar day a week, month or year before `today`, up to `today`. */
export function presetRange(id: PresetId, today: string): SearchRange {
  const from =
    id === 'week' ? addDays(today, -7) : shiftMonthKeepingDay(today, id === 'month' ? -1 : -12);
  return { from, to: today, preset: id };
}

/** A short day for the chip: "15 Oct", with the year when it is not `today`'s year. */
function chipDay(date: string, today: string): string {
  const [y = 1970, m = 1, d = 1] = date.split('-').map(Number);
  const text = new Intl.DateTimeFormat('en-GB', {
    day: 'numeric',
    month: 'short',
    timeZone: 'UTC',
  }).format(new Date(Date.UTC(y, m - 1, d)));
  return date.slice(0, 4) === today.slice(0, 4) ? text : `${text} ${y}`;
}

/** What the date chip says: "Any date", the preset's name, or the custom dates. */
export function rangeLabel(range: SearchRange | null, today: string): string {
  if (!range) return 'Any date';
  const preset = PRESETS.find((p) => p.id === range.preset);
  if (preset) return preset.label;
  if (range.from === range.to) return chipDay(range.from, today);
  return `${chipDay(range.from, today)} – ${chipDay(range.to, today)}`;
}
