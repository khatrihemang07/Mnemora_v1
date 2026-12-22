import type { SlashValues } from '../ui/markdown/slash';
import { clockParts, type DateFormat, formatDate, type TimeFormat } from './format';

/** Today's date and the current time in the General Settings formats, for the slash menu. */
export function slashValues(
  now: Date,
  dateFormat: DateFormat,
  timeFormat: TimeFormat,
): SlashValues {
  const { hm, period } = clockParts(now, timeFormat);
  return { date: formatDate(now, dateFormat), time: period ? `${hm} ${period}` : hm };
}
