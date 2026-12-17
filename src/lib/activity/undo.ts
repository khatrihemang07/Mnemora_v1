import type { ActivityRowView, RecordRef, UndoResult } from '../ipc/bindings';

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
  /** The button's label and what it does: `redo` undoes the Undo, `useInstead` keeps the later value. */
  action: { label: string; kind: 'redo' } | { label: string; kind: 'useInstead'; field: string };
}

/** The part of a clash's text shown in a toast, kept short. */
const short = (text: string, max = 24): string =>
  text.length > max ? `${text.slice(0, max - 1)}…` : text;

/**
 * The toast after an Undo. `what` names what was undone: the item's title (`undoSubject`).
 * A clash (a later change's value was replaced) says so and offers "Use ‹value› instead"; an Undo
 * of a creation that had later edits says it removed the item; any other is "Undid …" with Redo.
 */
export function undoOutcome(result: UndoResult, what: string): UndoOutcome {
  const first = result.clashes[0];
  if (first) {
    const fields = [...new Set(result.clashes.map((c) => fieldName(c.field)))].join(', ');
    const value = result.clashes.length === 1 ? ` ${short(first.replaced)}` : '';
    return {
      message: `Undid · your later ${fields}${value} replaced`,
      action: {
        label: `Use ${short(first.replaced)} instead`,
        kind: 'useInstead',
        field: first.field,
      },
    };
  }
  if (result.had_later_edits) {
    return {
      message: `Removed “${short(what, 40)}” (had later edits)`,
      action: { label: 'Undo', kind: 'redo' },
    };
  }
  return { message: `Undid “${short(what, 40)}”`, action: { label: 'Redo', kind: 'redo' } };
}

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

const KINDS = ['day', 'week', 'month'];

/**
 * "So far Day 2026-12-16 · 14:05" from `sofar/<kind>/<start>@<HH:MM>` (what Rust writes); the time
 * may be missing, or follow a slash from an older build.
 */
function soFarText(parts: string[]): string {
  const [kind, startAt, later] = parts;
  const [start, at] = (startAt ?? '').split('@');
  const time = at ?? later;
  const label =
    kind && KINDS.includes(kind) ? `${kind.charAt(0).toUpperCase()}${kind.slice(1)}` : '';
  const period = [label, start].filter(Boolean).join(' ');
  const clock = time && /^\d{1,2}:\d{2}$/.test(time) ? time : '';
  return ['So far', period].filter(Boolean).join(' ') + (clock ? ` · ${clock}` : '');
}

/**
 * "by AI" for the AI's changes (linked to its Conversation or Reflection by `origin`), "from Next"
 * for a fixed action on a Next item. Any other row has no mark.
 */
export function sourceMark(row: Pick<ActivityRowView, 'source' | 'origin'>): SourceMark | null {
  if (row.source === 'next') return { text: 'from Next', link: { kind: 'text' } };
  if (row.source !== 'ai') return null;
  const parts = (row.origin ?? '').split('/');
  const [head, ...rest] = parts;
  if (head === 'run' && rest[0])
    return {
      text: 'by AI',
      link: { kind: 'conversation', path: `/ai?conversation=${encodeURIComponent(rest[0])}` },
    };
  if (head === 'reflection' && rest[0] && rest[1] && KINDS.includes(rest[0]))
    return {
      text: 'by AI',
      link: { kind: 'reflection', path: `/ai/reflections?kind=${rest[0]}&date=${rest[1]}` },
    };
  if (head === 'sofar') return { text: `by AI · ${soFarText(rest)}`, link: { kind: 'text' } };
  return { text: 'by AI', link: { kind: 'text' } };
}

/** The records that some Undo row in `rows` put back: those changes have been undone. */
export function undoneRecords(rows: readonly Pick<ActivityRowView, 'undoes'>[]): Set<string> {
  const set = new Set<string>();
  for (const row of rows) if (row.undoes) set.add(recordKey(row.undoes));
  return set;
}
