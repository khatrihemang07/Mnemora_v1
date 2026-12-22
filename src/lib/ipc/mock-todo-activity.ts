/**
 * The browser mock's Task History, answering `activity_item` for a Task: the same readable lines
 * Rust builds from change-log snapshots (crates/todo/src/history.rs), as the rows the Todo
 * describer makes of them (crates/todo/src/activity.rs). The shared rule fixtures keep the two in
 * step (ADR 0009).
 */

import type { TimeFormat } from '../time/format';
import { repeatLabel } from '../ui/when-repeat';
import { formatHm } from '../ui/when-time';
import type { ActivityDay, ActivityRowView, ActivityTimeline, ItemRef } from './bindings';
import { detailOf, labelOf } from './mock-activity';

/** One line of a Task's History, before it is a row. */
interface HistoryLine {
  at: number;
  kind: string;
  text: string;
}

/** One change-log record of a Task, as the mock keeps it. */
export interface LogRecord {
  op: 'create' | 'update' | 'move' | 'tick' | 'delete' | 'restore';
  /** The editing session; a session keeps one record. */
  session: string | null;
  /** The Task as it was after the change, plus `deleted_at`. */
  snapshot: Record<string, unknown>;
  at: number;
  /** Insertion order, to break ties in `at` like the rowid does in Rust. */
  seq: number;
}

const MONTHS = ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'];
const WEEKDAYS = ['Sun', 'Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat'];

/** `Thu 22 Oct` for a `YYYY-MM-DD` date. */
function dayText(date: string): string {
  const [y = 0, m = 1, d = 1] = date.split('-').map(Number);
  const weekday = new Date(Date.UTC(y, m - 1, d)).getUTCDay();
  return `${WEEKDAYS[weekday]} ${d} ${MONTHS[m - 1]}`;
}

/** `22 Oct`: the day without its weekday. */
const shortDay = (date: string): string => dayText(date).split(' ').slice(1).join(' ');

const epochDay = (date: string): number => {
  const [y = 0, m = 1, d = 1] = date.split('-').map(Number);
  return Date.UTC(y, m - 1, d) / 86_400_000;
};

/** `Thu` and `Sat` within a week of each other, else whole days (a bare weekday would be ambiguous). */
function skipDays(from: string, to: string): [string, string] {
  const near = Math.abs(epochDay(to) - epochDay(from)) < 7;
  const name = (d: string) => (near ? dayText(d).split(' ')[0] : dayText(d)) as string;
  return [name(from), name(to)];
}

const str = (s: Record<string, unknown>, k: string): string | null =>
  typeof s[k] === 'string' ? (s[k] as string) : null;
const num = (s: Record<string, unknown>, k: string): number | null =>
  typeof s[k] === 'number' ? (s[k] as number) : null;

function repeatOf(s: Record<string, unknown>): string | null {
  const freq = str(s, 'repeat_freq');
  const every = num(s, 'repeat_every');
  if (freq === null || every === null) return null;
  return repeatLabel({
    freq,
    every,
    days: num(s, 'repeat_days'),
    mode: str(s, 'repeat_mode') ?? 'fixed',
  });
}

type Line = [HistoryLine['kind'], string];

/** The lines one record adds to its predecessor, in reading order. */
function recordLines(
  prev: Record<string, unknown> | null,
  base: { title: string | null; notes: string | null },
  rec: LogRecord,
  listLabel: (id: string | null) => string,
  titleOf: (id: string) => string,
): Line[] {
  const cur = rec.snapshot;
  if (prev === null) {
    if (rec.op !== 'create') return [];
    if (str(cur, 'repeat_of') === null) {
      const parent = str(cur, 'parent_id');
      return [parent ? ['subtask', `Added sub-task to ${titleOf(parent)}`] : ['create', 'Created']];
    }
    const due = str(cur, 'due_date');
    return [['done', due ? `Done (occurrence of ${shortDay(due)})` : 'Done']];
  }
  const out: Line[] = [];
  const wasDeleted = prev.deleted_at != null;
  const isDeleted = cur.deleted_at != null;
  if (!wasDeleted && isDeleted) out.push(['delete', 'Deleted']);
  if (wasDeleted && !isDeleted) out.push(['restore', 'Restored']);

  const oldDue = str(prev, 'due_date');
  const newDue = str(cur, 'due_date');
  const step =
    rec.op === 'tick' &&
    str(prev, 'state') === str(cur, 'state') &&
    oldDue !== null &&
    newDue !== null &&
    oldDue !== newDue;
  if (step && oldDue !== null && newDue !== null) {
    const [from, to] = skipDays(oldDue, newDue);
    out.push(
      cur.skipped === true
        ? ['skip', `Skipped (${from} → ${to})`]
        : newDue > oldDue
          ? ['done', `Done (occurrence of ${shortDay(oldDue)})`]
          : ['reopen', `Reopened (occurrence of ${shortDay(newDue)})`],
    );
  } else if (str(prev, 'state') !== str(cur, 'state')) {
    const state = str(cur, 'state');
    // A cascade is the parent's own line: "Done with 3 sub-tasks".
    const n = num(cur, 'cascaded') ?? 0;
    const taken = n > 0 ? ` with ${n} sub-task${n === 1 ? '' : 's'}` : '';
    out.push(
      state === 'done'
        ? ['done', `Done${taken}`]
        : state === 'wont'
          ? ['wont', `Won’t do${taken}`]
          : ['reopen', 'Reopened'],
    );
  }
  if (str(prev, 'parent_id') !== str(cur, 'parent_id')) {
    const was = str(prev, 'parent_id');
    const now = str(cur, 'parent_id');
    out.push(
      now !== null
        ? ['parent', `Moved under ${titleOf(now)}`]
        : ['parent', `Moved out of ${titleOf(was ?? '')}`],
    );
  }

  if (str(prev, 'list_id') !== str(cur, 'list_id')) {
    out.push([
      'list',
      `Moved ${listLabel(str(prev, 'list_id'))} → ${listLabel(str(cur, 'list_id'))}`,
    ]);
  }
  if (!step && oldDue !== newDue) {
    out.push([
      'date',
      `Due date ${oldDue === null ? 'no date' : dayText(oldDue)} → ${newDue === null ? 'no date' : dayText(newDue)}`,
    ]);
  }
  const oldTime = str(prev, 'due_time');
  const newTime = str(cur, 'due_time');
  if (oldTime !== newTime) {
    if (oldTime === null) out.push(['time', `Time set to ${newTime}`]);
    else if (newTime === null) out.push(['time', 'Time removed']);
    else out.push(['time', `Time ${oldTime} → ${newTime}`]);
  }
  if (!step) {
    const oldRepeat = repeatOf(prev);
    const newRepeat = repeatOf(cur);
    if (oldRepeat !== newRepeat) {
      if (oldRepeat === null) out.push(['repeat', `Repeat set: ${newRepeat}`]);
      else if (newRepeat === null) out.push(['repeat', 'Repeat removed']);
      else out.push(['repeat', `Repeat ${oldRepeat} → ${newRepeat}`]);
    }
  }
  if (num(prev, 'priority') !== num(cur, 'priority')) {
    out.push([
      'priority',
      `Priority P${num(prev, 'priority') ?? 4} → P${num(cur, 'priority') ?? 4}`,
    ]);
  }
  // Only an editing session edits text, and its record can be rewritten after other changes, so
  // the text is compared with what it was before the session (`base`), not with the neighbour.
  if (rec.session !== null) {
    if (str(cur, 'title') !== base.title) out.push(['title', 'Title edited']);
    if (str(cur, 'notes') !== base.notes) out.push(['notes', 'Notes edited']);
  }
  return out;
}

/** A Task's History lines from its records, newest line first. */
function historyOf(
  records: LogRecord[],
  listLabel: (id: string | null) => string,
  titleOf: (id: string) => string,
): { line: HistoryLine; seq: number; due: string | null }[] {
  const ordered = [...records].sort((a, b) => a.at - b.at || a.seq - b.seq);
  const batches: { line: HistoryLine; seq: number; due: string | null }[][] = [];
  let prev: Record<string, unknown> | null = null;
  let base: { title: string | null; notes: string | null } | null = null;
  for (const rec of ordered) {
    const text = { title: str(rec.snapshot, 'title'), notes: str(rec.snapshot, 'notes') };
    batches.push(
      recordLines(prev, base ?? text, rec, listLabel, titleOf).map(([kind, line]) => ({
        line: { at: rec.at, kind, text: line },
        seq: rec.seq,
        due: str(rec.snapshot, 'due_date'),
      })),
    );
    // A session settles the text; so do creating and a tick (a Checklist reset).
    if (base === null || rec.session !== null || rec.op === 'create' || rec.op === 'tick') {
      base = text;
    }
    prev = rec.snapshot;
  }
  return batches.reverse().flat();
}

/** The Activity kind of a History line (crates/todo/src/activity.rs `kind_of`). */
const KIND_OF: Record<string, string> = {
  create: 'created',
  done: 'done',
  wont: 'wont',
  skip: 'skipped',
  reopen: 'reopened',
  list: 'moved',
  date: 'due',
  time: 'due',
  priority: 'priority',
  title: 'edited',
  notes: 'edited',
  delete: 'deleted',
  restore: 'restored',
  repeat: 'repeat',
  subtask: 'subtask_added',
  parent: 'subtask_moved',
};

/** What happened to one Comment of the Task, in the order it happened. */
export interface CommentEvent {
  commentId: string;
  kind: 'commented' | 'comment_edited' | 'comment_deleted' | 'restored';
  at: number;
  seq: number;
  body: string;
}

const COMMENT_LINES: Record<CommentEvent['kind'], string> = {
  commented: 'Commented',
  comment_edited: 'Comment edited',
  comment_deleted: 'Comment deleted',
  restored: 'Comment restored',
};

const SNIPPET_CHARS = 120;
const WEEKDAY_NAMES = ['Sun', 'Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat'];

/** A passage cut at 120 characters, with an ellipsis (crates/core `activity::text::excerpt`). */
function snippet(body: string): string {
  const flat = body.split(/\s+/).filter(Boolean).join(' ');
  const chars = [...flat];
  return chars.length > SNIPPET_CHARS ? `${chars.slice(0, SNIPPET_CHARS - 1).join('')}…` : flat;
}

/** The local day of an instant in UTC, the zone the shared fixtures read History in. */
function dayOf(ms: number): string {
  return new Date(ms).toISOString().slice(0, 10);
}

/** The Task an answer is about, as it stands now. */
export interface TaskStanding {
  item: ItemRef;
  title: string;
  status: ActivityRowView['status'];
  /** The Task's current Due date. */
  due: string | null;
}

/**
 * A Task's History as `activity_item` answers it: its lines and its Comments' rows, newest first,
 * in days (UTC, the mock's zone), at most `limit` rows after `cursor` (a row's position, as text).
 */
export function taskTimeline(
  records: LogRecord[],
  comments: CommentEvent[],
  listLabel: (id: string | null) => string,
  titleOf: (id: string) => string,
  standing: TaskStanding,
  cursor: string | null,
  limit: number,
  device: { id: string; name: string },
  /** The Sub-tasks added to this Task (the creation of each): "Added sub-task Y" on the parent. */
  subtaskAdds: { at: number; seq: number; title: string }[] = [],
  format: TimeFormat = '12h',
): ActivityTimeline {
  const row = (
    at: number,
    kind: string,
    line: string,
    excerpt: string | null,
    date: string | null,
  ): Omit<ActivityRowView, 'key'> => ({
    item: standing.item,
    kind,
    label: labelOf(standing.item.module, kind),
    detail: detailOf(labelOf(standing.item.module, kind), line),
    at,
    line,
    excerpt,
    title: standing.title,
    date,
    status: standing.status,
    device_id: device.id,
    device: device.name,
    this_device: true,
    existed: false,
    source: null,
    origin: null,
    // The Todo mock keeps no before-values, so a Task made in the browser has no Undo.
    record: { device: device.id, seq: 0 },
    undoable: false,
    undone: false,
    undoes: null,
    clashes: [],
    link: `mnemora://todo?view=all&task=${standing.item.id}`,
    conflict: null,
  });
  // One batch per record, newest first; a record's lines keep their reading order.
  const batches: { at: number; seq: number; rows: Omit<ActivityRowView, 'key'>[] }[] = [];
  const lines = historyOf(records, listLabel, titleOf);
  for (const entry of lines) {
    const kind = KIND_OF[entry.line.kind];
    if (!kind) continue;
    const last = batches[batches.length - 1];
    // As Rust's `shown_line`: a Due time's line names it as the Time format says.
    const text =
      entry.line.kind === 'time'
        ? entry.line.text.replace(/\d{2}:\d{2}/g, (hm) => formatHm(hm, format))
        : entry.line.text;
    const made = row(entry.line.at, kind, text, null, entry.due);
    if (last && last.seq === entry.seq) last.rows.push(made);
    else batches.push({ at: entry.line.at, seq: entry.seq, rows: [made] });
  }
  for (const e of subtaskAdds) {
    batches.push({
      at: e.at,
      seq: e.seq,
      rows: [row(e.at, 'subtask_added', `Added sub-task ${e.title}`, null, standing.due)],
    });
  }
  for (const e of comments) {
    batches.push({
      at: e.at,
      seq: e.seq,
      rows: [row(e.at, e.kind, COMMENT_LINES[e.kind], snippet(e.body), standing.due)],
    });
  }
  batches.sort((a, b) => b.at - a.at || b.seq - a.seq);
  const rows = batches
    .flatMap((b) => b.rows)
    .map((r, i) => ({ ...r, key: String(i).padStart(9, '0') }));
  const start = cursor === null ? 0 : Number(cursor) + 1;
  const shown = rows.slice(start, start + limit);
  const days: ActivityDay[] = [];
  for (const r of shown) {
    const date = dayOf(r.at);
    const last = days[days.length - 1];
    if (last && last.date === date) last.rows.push(r);
    else
      days.push({
        date,
        weekday: WEEKDAY_NAMES[new Date(`${date}T00:00:00Z`).getUTCDay()] ?? '',
        rows: [r],
      });
  }
  const more = start + limit < rows.length;
  return {
    days,
    next: more ? String(start + shown.length - 1) : null,
    top: cursor === null ? (shown[0]?.key ?? null) : null,
  };
}
