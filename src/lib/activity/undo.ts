import type { ActivityRowView, Clash, Origin, RecordRef, UndoResult } from '../ipc/bindings';
import { parseOrigin } from '../origin';
import { dateParts } from '../time/day-heading';
import type { TimeFormat } from '../time/format';
import { formatHm } from '../ui/when-time';

/** How a snapshot key reads to a person ("due_date" is "Due date"). */
const FIELD_NAMES: Record<string, string> = {
  title: 'Title',
  due_date: 'Due date',
  due_time: 'Due time',
  due: 'Due date',
  priority: 'Priority',
  list: 'List',
  list_id: 'List',
  notes: 'Notes',
  note: 'Notes',
  status: 'Status',
  body: 'Text',
  text: 'Text',
  page_date: 'Page',
  date: 'Page',
  repeat: 'Repeat',
  repeats: 'Repeat',
  reminder: 'Reminder',
  tags: 'Tags',
};

/** A snapshot key as a label: known keys by name, any other with its underscores made spaces. */
export function fieldName(key: string): string {
  const known = FIELD_NAMES[key];
  if (known) return known;
  const spaced = key.replace(/_/g, ' ').trim();
  return spaced === '' ? key : spaced.charAt(0).toUpperCase() + spaced.slice(1);
}

/** A change record as a key, for lookups. */
export const recordKey = (r: RecordRef): string => `${r.device}/${r.seq ?? ''}`;

/** What the toast after an Undo says, and the one follow-up button it offers. */
export interface UndoOutcome {
  message: string;
  /** The button's label and what it does: `redo` undoes the Undo, `useInstead` keeps every later value it replaced. */
  action: { label: string; kind: 'redo' } | { label: string; kind: 'useInstead'; fields: string[] };
}

/** The label of the one button that keeps what an Undo replaced, in the toast and on the row. */
export const USE_MINE = 'Use mine instead';

const ISO_DAY = /^\d{4}-\d{2}-\d{2}$/;

/** A clash's value as the app reads it elsewhere: a day as "Wed 23 Dec", any other text as it is. */
export function valueText(value: string): string {
  if (!ISO_DAY.test(value)) return value;
  const { d, part } = dateParts(value);
  return `${part({ weekday: 'short' })} ${d} ${part({ month: 'short' })}`;
}

/** The later values an Undo replaced, compactly: "Due date Fri 20 Dec, Title Draft". */
export const clashesText = (clashes: readonly Clash[], format: TimeFormat): string =>
  clashes
    .map((c) => {
      const value = c.field === 'due_time' ? formatHm(c.replaced, format) : valueText(c.replaced);
      return `${fieldName(c.field)} ${short(value)}`;
    })
    .join(', ');

/** The part of a clash's text shown in a toast, kept short. */
const short = (text: string, max = 24): string =>
  text.length > max ? `${text.slice(0, max - 1)}…` : text;

/**
 * The toast after an Undo. `what` names what was undone: the item's title (`undoSubject`).
 * A clash (later changes' values were replaced) lists them and offers "Use mine instead", which keeps all of them; an Undo
 * of a creation that had later edits says it removed the item; any other is "Undid …" with Redo.
 */
export function undoOutcome(result: UndoResult, what: string, format: TimeFormat): UndoOutcome {
  if (result.clashes.length > 0) {
    return {
      message: `Undid “${short(what, 40)}” · your later ${clashesText(result.clashes, format)} replaced`,
      action: {
        label: USE_MINE,
        kind: 'useInstead',
        fields: result.clashes.map((c) => c.field),
      },
    };
  }
  if (result.had_later_edits) {
    return {
      message: `Removed “${short(what, 40)}” (had later edits)`,
      action: { label: 'Undo', kind: 'redo' },
    };
  }
  return { message: undidText(what), action: { label: 'Redo', kind: 'redo' } };
}

/** The plain Undo toast: `Undid “Title”`. */
export const undidText = (what: string): string => `Undid “${short(what, 40)}”`;

/** The toast after a Redo, worded as the Undo's: `Redid “Title”`. */
export const redidText = (what: string): string => `Redid “${short(what, 40)}”`;

/** A row's change as one phrase: "Moved to Mon", or just the label. */
export const changeText = (row: Pick<ActivityRowView, 'label' | 'detail'>): string =>
  row.detail ? `${row.label} ${row.detail}` : row.label;

/** What an Undo toast calls the item: its title, or the change's words when it has none. */
export const undoSubject = (row: Pick<ActivityRowView, 'label' | 'detail' | 'title'>): string =>
  row.title.trim() || changeText(row);

/** Where a "by AI" mark points. */
export type OriginLink =
  | { kind: 'conversation'; path: string }
  | { kind: 'reflection'; path: string }
  | { kind: 'text' };

/** The small mark after a row's change: its words and, when it names a place, where it goes. */
export interface SourceMark {
  text: string;
  link: OriginLink;
}

/**
 * "So far · Wed 16 Dec · 14:05" from a So far's origin. A Week reads "So far · week of 14 Dec", a
 * Month "So far · December"; the time may be missing (an older build).
 */
function soFarText(origin: Extract<Origin, { type: 'so_far' }>, format: TimeFormat): string {
  const { period, start, at } = origin;
  const { d, part } = dateParts(start);
  let text = '';
  if (period === 'day') text = `${part({ weekday: 'short' })} ${d} ${part({ month: 'short' })}`;
  else if (period === 'week') text = `week of ${d} ${part({ month: 'short' })}`;
  else text = part({ month: 'long' });
  return ['So far', text, at && formatHm(at, format)].filter(Boolean).join(' · ');
}

/**
 * "by AI" for the AI's changes (linked to its Conversation or Reflection by `origin`), "from Next"
 * for a fixed action on a Next item. Any other row has no mark.
 */
export function sourceMark(
  row: Pick<ActivityRowView, 'source' | 'origin'>,
  format: TimeFormat,
): SourceMark | null {
  if (row.source === 'next') return { text: 'from Next', link: { kind: 'text' } };
  if (row.source !== 'ai') return null;
  const origin = parseOrigin(row.origin);
  switch (origin?.type) {
    case 'run':
      return {
        text: 'by AI',
        link: {
          kind: 'conversation',
          path: `/ai?conversation=${encodeURIComponent(origin.conversation)}`,
        },
      };
    case 'reflection':
      return {
        text: 'by AI',
        link: {
          kind: 'reflection',
          path: `/ai/reflections?kind=${origin.period}&date=${origin.start}`,
        },
      };
    case 'so_far':
      return { text: `by AI · ${soFarText(origin, format)}`, link: { kind: 'text' } };
    default:
      return { text: 'by AI', link: { kind: 'text' } };
  }
}

/** The records that some Undo row in `rows` put back: those changes have been undone. */
export function undoneRecords(rows: readonly Pick<ActivityRowView, 'undoes'>[]): Set<string> {
  const set = new Set<string>();
  for (const row of rows) if (row.undoes) set.add(recordKey(row.undoes));
  return set;
}
