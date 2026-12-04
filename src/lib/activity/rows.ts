import type { ActivityRowView, ActivitySource } from '../ipc/bindings';
import type { RoutePath } from '../router';
import { clockParts, type TimeFormat } from '../time/format';
import { moduleHue, moduleName } from './modules';

/** The hue token (`--hue-todo`) of a Module's rows: its manifest's accent, neutral when unknown. */
export const hueOf = moduleHue;

/** What a Module is called in a row's tags and the Module chips: its manifest's name. */
export const moduleLabel = moduleName;

/** One muted word of a row's tag line. */
export interface Tag {
  kind: 'module' | 'device' | 'source' | 'existed' | 'deleted';
  text: string;
}

export interface TagContext {
  /** The page is filtered to one Module, so every row's Module would only repeat it. */
  oneModule: boolean;
  /** What Rust calls each source (`activity_options`); a source not in it reads as its id. */
  sources?: ActivitySource[];
}

/**
 * The tags a row shows, and only the ones that are not the default: its Module (unless the page is
 * filtered to one), the device when it is not this one, where it came from (widget, Quick add,
 * Automatic, and "via Sync" for what another device made), "Already existed", and "deleted" for a
 * deleted item.
 */
export function tagsOf(row: ActivityRowView, ctx: TagContext): Tag[] {
  const tags: Tag[] = [];
  if (!ctx.oneModule) tags.push({ kind: 'module', text: moduleLabel(row.item.module) });
  if (!row.this_device) tags.push({ kind: 'device', text: row.device });
  if (row.source) {
    const named = ctx.sources?.find((s) => s.id === row.source)?.label;
    tags.push({ kind: 'source', text: named ?? row.source });
  }
  if (!row.this_device) tags.push({ kind: 'source', text: 'via Sync' });
  if (row.existed) tags.push({ kind: 'existed', text: 'Already existed' });
  if (row.status === 'deleted') tags.push({ kind: 'deleted', text: 'deleted' });
  return tags;
}

/** A row that is a Conflict still waiting for the person (Sync raises these on a record's own row). */
export const isConflict = (row: Pick<ActivityRowView, 'conflict'>): boolean => row.conflict != null;

/** Where a Conflict row's Resolve link goes: that Conflict's Compare page, or the Conflicts list. */
export function resolvePathOf(row: Pick<ActivityRowView, 'conflict'>): RoutePath {
  return row.conflict ? `/sync/conflicts/${encodeURIComponent(row.conflict)}` : '/sync/conflicts';
}

/** "09:31" or "9:31 AM", the way the Time format Preference says. */
export function timeText(ms: number, format: TimeFormat): string {
  const { hm, period } = clockParts(new Date(ms), format);
  return period ? `${hm} ${period}` : hm;
}

const WEEKDAYS = ['Sun', 'Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat'];
const MONTHS = ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'];

/** "15:05" for today, "Wed 2 Dec 15:05" for another day (a History line's small print). */
export function stampText(ms: number, now: Date, format: TimeFormat): string {
  const at = new Date(ms);
  const time = timeText(ms, format);
  const same =
    at.getFullYear() === now.getFullYear() &&
    at.getMonth() === now.getMonth() &&
    at.getDate() === now.getDate();
  if (same) return time;
  return `${WEEKDAYS[at.getDay()]} ${at.getDate()} ${MONTHS[at.getMonth()]} ${time}`;
}

/** Where a row came from, as one muted phrase: "Phone · via Sync", "widget", or nothing for this device. */
export function originText(row: ActivityRowView, sources?: ActivitySource[]): string {
  return tagsOf(row, { oneModule: true, sources })
    .filter((t) => t.kind === 'device' || t.kind === 'source')
    .map((t) => t.text)
    .join(' · ');
}

/** The separator between the parts of a muted line. Written out, as a template drops a space beside a block. */
export const DOT = ' · ';

/**
 * The History panel's small line: "Todo · History · 2 changes" (the count once there are rows; "50+"
 * while earlier rows are still to be read).
 */
export function historySubtitle(module: string, count: number, more = false): string {
  const parts = [moduleLabel(module), 'History'];
  if (count > 0)
    parts.push(`${count}${more ? '+' : ''} ${count === 1 && !more ? 'change' : 'changes'}`);
  return parts.join(DOT);
}

/** A History line's small print: "09:40 · Pixel 8", or just the time for this device. */
export function smallPrint(
  row: ActivityRowView,
  now: Date,
  format: TimeFormat,
  sources?: ActivitySource[],
): string {
  return [stampText(row.at, now, format), originText(row, sources)].filter(Boolean).join(DOT);
}
