import { moduleLabel } from '../../lib/activity/rows';
import type { ActivityKind, ActivityOptions, ActivityQuery, ItemRef } from '../../lib/ipc/bindings';
import { addDays } from '../../lib/ui/calendar';
import { dayText } from '../../lib/ui/when-grid';

/** The date chip's choices besides one chosen day (`YYYY-MM-DD`). */
export type RangePreset = 'any' | 'today' | 'yesterday' | '7' | '30';

/** What the Activity page shows, as the person narrowed it. */
export interface ActivityFilters {
  /** `all`, or one Module's id (the Module chips). */
  module: string;
  /** Kinds ticked or unticked against their default, by `module:kind` (two Modules may both have a "deleted"). A kind not here is as it comes: on, unless hidden by default. */
  kinds: Record<string, boolean>;
  /** Only these devices (by id); none means every device. */
  devices: string[];
  /** Only these sources; none means every source. */
  sources: string[];
  /** A preset, or one day `YYYY-MM-DD`. */
  range: string;
  /** What the search field holds. Not kept between visits. */
  words: string;
  /** Only this item's rows ("Show only this in the list"). Not kept between visits. */
  item: ItemRef | null;
  /** The item's title, for the chip that takes the filter off. */
  itemTitle: string;
}

export const MODULE_ALL = 'all';

export const NO_FILTERS: ActivityFilters = {
  module: MODULE_ALL,
  kinds: {},
  devices: [],
  sources: [],
  range: 'any',
  words: '',
  item: null,
  itemTitle: '',
};

/** What a kind is filed under in `kinds` and named by in the question: its Module and its name. */
export const kindKey = (kind: Pick<ActivityKind, 'module' | 'kind'>): string =>
  `${kind.module}:${kind.kind}`;

/** Whether a kind shows: as ticked, or by its default (hidden kinds are off until asked for). */
export const kindOn = (f: ActivityFilters, kind: ActivityKind): boolean =>
  f.kinds[kindKey(kind)] ?? !kind.hidden;

/** Ticks or unticks a kind. Back at its default it stops being a filter. */
export function setKind(f: ActivityFilters, kind: ActivityKind, on: boolean): ActivityFilters {
  const kinds = { ...f.kinds };
  if (on === !kind.hidden) delete kinds[kindKey(kind)];
  else kinds[kindKey(kind)] = on;
  return { ...f, kinds };
}

/** Adds the value to a list, or takes it out. */
export function toggled(list: string[], value: string): string[] {
  return list.includes(value) ? list.filter((v) => v !== value) : [...list, value];
}

/**
 * How many things the Filters button counts: kinds that are not as they come, devices and sources
 * that are narrowed to. The Module chips, the date and the search field have their own place.
 */
export function activeCount(f: ActivityFilters): number {
  return Object.keys(f.kinds).length + f.devices.length + f.sources.length;
}

/** Whether Clear has anything to clear: the Module, the kinds, the devices, the sources or the one item. */
export const canClear = (f: ActivityFilters): boolean =>
  f.module !== MODULE_ALL || activeCount(f) > 0 || f.item !== null;

/** Clear: the Module, kinds, devices, sources and the one item go back to how they come; the date and the search stay. */
export const clearFilters = (f: ActivityFilters): ActivityFilters => ({
  ...NO_FILTERS,
  range: f.range,
  words: f.words,
});

/** Whether anything at all is narrowing the page. */
export const isFiltered = (f: ActivityFilters): boolean =>
  canClear(f) || f.range !== 'any' || f.words.trim() !== '';

/** The first and last day a range covers, `YYYY-MM-DD`, or none for any date. */
export function rangeDays(range: string, today: string): { from?: string; to?: string } {
  switch (range) {
    case 'any':
      return {};
    case 'today':
      return { from: today, to: today };
    case 'yesterday':
      return { from: addDays(today, -1), to: addDays(today, -1) };
    case '7':
      return { from: addDays(today, -6), to: today };
    case '30':
      return { from: addDays(today, -29), to: today };
    default:
      return { from: range, to: range };
  }
}

/** What the date chip says. */
export function rangeLabel(range: string, today: string): string {
  switch (range) {
    case 'any':
      return 'Any date';
    case 'today':
      return 'Today';
    case 'yesterday':
      return 'Yesterday';
    case '7':
      return 'Last 7 days';
    case '30':
      return 'Last 30 days';
    default:
      return dayText(range, today);
  }
}

/** The question Rust is asked. `kinds` (as `module:kind`) is only sent when some kind was ticked or unticked. */
export function toQuery(f: ActivityFilters, kinds: ActivityKind[], today: string): ActivityQuery {
  const query: ActivityQuery = {
    modules: f.module === MODULE_ALL ? [] : [f.module],
    devices: f.devices,
    sources: f.sources,
    ...rangeDays(f.range, today),
  };
  if (Object.keys(f.kinds).length > 0) query.kinds = kinds.filter((k) => kindOn(f, k)).map(kindKey);
  const words = f.words.trim();
  if (words) query.words = words;
  if (f.item) query.item = f.item;
  return query;
}

/** What is narrowing the page, in words, for the phone's summary line. */
export function summaryParts(f: ActivityFilters, options: ActivityOptions | undefined): string[] {
  const parts: string[] = [];
  if (f.item) parts.push(`only ${f.itemTitle || 'one item'}`);
  if (f.module !== MODULE_ALL) parts.push(moduleLabel(f.module));
  for (const [key, on] of Object.entries(f.kinds)) {
    const found = options?.kinds.find((k) => kindKey(k) === key);
    const label = found?.label ?? key;
    // Two Modules may share a kind's name, so say whose it is unless the page is about one Module.
    const whose = found && f.module === MODULE_ALL ? ` in ${moduleLabel(found.module)}` : '';
    parts.push(`${on ? 'with' : 'no'} ${label}${whose}`);
  }
  for (const id of f.devices) parts.push(options?.devices.find((d) => d.id === id)?.name ?? id);
  for (const id of f.sources) parts.push(options?.sources.find((s) => s.id === id)?.label ?? id);
  return parts;
}

const isStrings = (v: unknown): v is string[] =>
  Array.isArray(v) && v.every((x) => typeof x === 'string');

/** Reads the saved filters (a Device setting holding JSON); anything unreadable is as it comes. */
export function parseSaved(json: unknown): ActivityFilters {
  if (typeof json !== 'string' || json === '') return NO_FILTERS;
  try {
    const v = JSON.parse(json) as Partial<Record<keyof ActivityFilters, unknown>>;
    const kinds: Record<string, boolean> = {};
    if (v.kinds && typeof v.kinds === 'object' && !Array.isArray(v.kinds))
      for (const [k, on] of Object.entries(v.kinds)) if (typeof on === 'boolean') kinds[k] = on;
    return {
      module: typeof v.module === 'string' ? v.module : MODULE_ALL,
      kinds,
      devices: isStrings(v.devices) ? v.devices : [],
      sources: isStrings(v.sources) ? v.sources : [],
      range: typeof v.range === 'string' ? v.range : 'any',
      words: '',
      item: null,
      itemTitle: '',
    };
  } catch {
    return NO_FILTERS;
  }
}

/** The filters as saved on this device. What was typed in the search field, and the one item, are not kept. */
export function serialize(f: ActivityFilters): string {
  const { words: _words, item: _item, itemTitle: _title, ...kept } = f;
  return JSON.stringify(kept);
}

/** A filter naming a Module, device or kind that no longer exists would show nothing: it is dropped. */
export function stillThere(f: ActivityFilters, options: ActivityOptions): ActivityFilters {
  const kindKeys = new Set(options.kinds.map(kindKey));
  return {
    ...f,
    module: f.module === MODULE_ALL || options.modules.includes(f.module) ? f.module : MODULE_ALL,
    kinds: Object.fromEntries(Object.entries(f.kinds).filter(([k]) => kindKeys.has(k))),
    devices: f.devices.filter((id) => options.devices.some((d) => d.id === id)),
    sources: f.sources.filter((id) => options.sources.some((s) => s.id === id)),
  };
}
