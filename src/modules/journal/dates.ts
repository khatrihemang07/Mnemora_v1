import { dateParts } from '../../lib/time/day-heading';
import type { TimeFormat } from '../../lib/time/format';
import { addDays } from '../../lib/ui/calendar';

const MINUTE_MS = 60_000;
const pad = (n: number) => String(n).padStart(2, '0');

/** `YYYY-MM-DD` of `now` on the device's calendar: the default Page for a new Entry. */
export function localDateString(now: Date): string {
  return `${now.getFullYear()}-${pad(now.getMonth() + 1)}-${pad(now.getDate())}`;
}

/** The wall-clock time an Entry was written, in the zone it was written in (not the viewer's). */
export function writtenTime(writtenAt: number, offsetMin: number, format: TimeFormat): string {
  const wall = new Date(writtenAt + offsetMin * MINUTE_MS);
  const h = wall.getUTCHours();
  const m = pad(wall.getUTCMinutes());
  if (format === '24h') return `${pad(h)}:${m}`;
  return `${h % 12 || 12}:${m} ${h < 12 ? 'AM' : 'PM'}`;
}

/** "Mon 19 Oct": the short date stacked above an Entry's time. */
function shortDate(date: string): string {
  const { d, part } = dateParts(date);
  return `${part({ weekday: 'short' })} ${d} ${part({ month: 'short' })}`;
}

/** "Thu 15 Oct", with the year when it is not `today`'s year: a date named in a sentence or chip. */
export function dayLabel(date: string, today: string): string {
  const year = date.slice(0, 4);
  return shortDate(date) + (year !== today.slice(0, 4) ? ` ${year}` : '');
}

/** The toast after the New entry sheet adds an Entry: "Entry added to Today". */
export function entryAddedMessage(date: string, today: string): string {
  return `Entry added to ${chipLabel(date, today)}`;
}

/** The composer and editor date chip: "Today", "Yesterday" or the short date. */
export function chipLabel(date: string, today: string): string {
  if (date === today) return 'Today';
  if (date === addDays(today, -1)) return 'Yesterday';
  return dayLabel(date, today);
}

/** The calendar day on the wall clock of the zone an instant was written in. */
function wallDate(at: number, offsetMin: number): string {
  return new Date(at + offsetMin * MINUTE_MS).toISOString().slice(0, 10);
}

/**
 * The date to show with an Entry's time: null when it was written on the Page's own date (in the
 * zone it was written in), else a short date, with the year when it differs from the Page's.
 */
export function writtenDateLabel(
  writtenAt: number,
  offsetMin: number,
  pageDate: string,
): string | null {
  const wd = wallDate(writtenAt, offsetMin);
  if (wd === pageDate) return null;
  const year = wd.slice(0, 4);
  return shortDate(wd) + (year !== pageDate.slice(0, 4) ? ` ${year}` : '');
}

/** The tooltip text for an Entry's time: the full date, time and zone it was written in. */
export function fullWritten(
  writtenAt: number,
  offsetMin: number,
  tz: string,
  format: TimeFormat,
): string {
  const { y, d, part } = dateParts(wallDate(writtenAt, offsetMin));
  const date = `${part({ weekday: 'long' })}, ${d} ${part({ month: 'long' })} ${y}`;
  return `Written ${date} at ${writtenTime(writtenAt, offsetMin, format)} (${tz})`;
}

/** The tooltip text for the "edited" mark: "Edited Tue 20 Oct, 14:02". */
export function editedLabel(editedAt: number, offsetMin: number, format: TimeFormat): string {
  return `Edited ${shortDate(wallDate(editedAt, offsetMin))}, ${writtenTime(editedAt, offsetMin, format)}`;
}

/** The faint desktop header summary, e.g. "2 entries · 40 words". */
export function pageSummary(entries: number, words: number): string {
  return `${entries} ${entries === 1 ? 'entry' : 'entries'} · ${words} ${words === 1 ? 'word' : 'words'}`;
}

/** "September 2026": the month divider text (the UI uppercases it). */
export function monthLabel(date: string): string {
  const { y, part } = dateParts(date);
  return `${part({ month: 'long' })} ${y}`;
}

/** Which way a window opened on a far date lies from Today. */
export type Away = 'past' | 'future' | null;

/** A floating jump pill: where it goes and which edge of the feed it sits at (the edge it points to). */
export interface JumpPill {
  target: 'today' | 'upcoming' | 'new';
  edge: 'top' | 'bottom';
}

/**
 * The one jump pill to show, if any. The feed runs oldest to newest; Today spans `todayTop` to
 * `todayEnd` (Infinity when nothing follows it) and `upcomingTop` is where the first future Page
 * starts (null: none loaded). More than a screen above Today "↓ Today" sits at the bottom; more
 * than a screen past the END of Today "↑ Today" sits at the top (inside a tall Today there is
 * nothing to go back to); otherwise "↓ Upcoming (n)" sits at the bottom while the first future
 * Page is still below the visible bottom. `away` is a window opened on a far date, where Today is
 * not loaded: the Today pill shows at once, pointing the way back. While `unseen` Entries from
 * another device wait below, "↓ New entries" takes the bottom spot from "↓ Today" and "↓ Upcoming"
 * (a way back from a far window or from the future still wins).
 */
export function jumpPill(
  scrollTop: number,
  viewportHeight: number,
  todayTop: number,
  todayEnd: number,
  upcomingTop: number | null,
  away: Away = null,
  unseen = 0,
): JumpPill | null {
  if (away) return { target: 'today', edge: away === 'past' ? 'bottom' : 'top' };
  if (scrollTop - todayEnd > viewportHeight) return { target: 'today', edge: 'top' };
  if (unseen > 0) return { target: 'new', edge: 'bottom' };
  if (todayTop - scrollTop > viewportHeight) return { target: 'today', edge: 'bottom' };
  if (upcomingTop !== null && upcomingTop >= scrollTop + viewportHeight) {
    return { target: 'upcoming', edge: 'bottom' };
  }
  return null;
}

/** How the "↓/↑ Today" hop travels. */
export interface HopPlan {
  /** Where to jump instantly before gliding (px from the list top); null: just glide. */
  preJump: number | null;
}

/**
 * Plans a hop to Today's header at `todayTop`. Rows far from view are only estimated, so a long
 * smooth scroll stops short. When Today is more than `screens` (the caller's choice) viewport heights away, jump first
 * to one viewport short of it, on the side the view comes from (above from the past, below from
 * the future), so the glide covers one measured screen. Nearer hops, and a view with no height
 * yet, just glide.
 */
export function hopPlan(
  scrollTop: number,
  viewportHeight: number,
  todayTop: number,
  screens: number,
): HopPlan {
  if (viewportHeight <= 0 || Math.abs(todayTop - scrollTop) <= screens * viewportHeight) {
    return { preJump: null };
  }
  const side = scrollTop < todayTop ? -viewportHeight : viewportHeight;
  return { preJump: Math.max(0, todayTop + side) };
}
