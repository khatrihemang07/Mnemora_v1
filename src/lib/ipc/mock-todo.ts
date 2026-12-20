/**
 * In-memory Todo for the browser-only IPC mock. Mirrors the rules in crates/todo (titles are
 * non-blank, one line and at most 500 characters; new Tasks go last; complete and reopen; Lists
 * with folded-unique names, delete choices with restore, and moving Tasks; Due dates with the
 * past-date and time-only rules, Today and Upcoming groups, Reschedule of the Overdue Tasks; Repeats that record
 * done copies, rewind, skip and the paged Done view). Every
 * result is a JSON copy, like real IPC: handing out live objects would let the UI mutate the
 * "database". The shared rule fixtures (fixtures/todo-rules.json) keep it in step with Rust.
 */

import { addDays } from '../ui/calendar';
import {
  anchoredOn,
  firstMatch,
  nextDue,
  type RepeatRule,
  ruleProblem,
  settleRule,
} from '../ui/when-repeat';
import type {
  AllView,
  AppError,
  Comment,
  Completion,
  DayCount,
  DeleteChoice,
  DoneInLists,
  DoneView,
  DueChange,
  GroupBy,
  GroupKey,
  InboxView,
  ListDeletion,
  ListDone,
  ListView,
  LocalNow,
  NewTaskDetails,
  NewWhen,
  ParseRequest,
  QuickEdit,
  Rescheduled,
  SidebarView,
  Task,
  TaskGroup,
  TaskSort,
  TodayView,
  TodoCounts,
  TodoList,
  TodoListsMergedEvent,
  TreeCounts,
  UpcomingView,
} from './bindings';
import { occurrenceId } from './mock-occurrence';
import { type Doc, textMerge, textOf } from './mock-sync-merge';
import { type CommentEvent, type LogRecord, taskTimeline } from './mock-todo-activity';
import {
  compareTasks,
  groupTasks,
  readPrefs,
  sortLists,
  type ViewPrefs,
} from './mock-todo-arrange';
import { keyAfter, placeKey } from './mock-todo-order';
import { parseText } from './mock-todo-parse';
import { searchTasks } from './mock-todo-search';
import { nestTasks } from './mock-todo-tree';

const MAX_TITLE_CHARS = 500;
const MAX_LIST_NAME_CHARS = 60;
const MAX_EMOJI_CHARS = 16;
const MAX_COMMENT_CHARS = 5000;

const fail = (code: AppError['code'], message: string): AppError => ({
  code,
  message,
  details: null,
});
const copy = <T>(v: T): T => JSON.parse(JSON.stringify(v));

/** Mirrors `validate_title`: returns the trimmed title or throws a validation error. */
export function validateTitle(title: string): string {
  const t = title.trim();
  if (!t) throw fail('validation', 'A Task needs a title');
  if (/[\n\r]/.test(t)) throw fail('validation', 'A title must be a single line');
  if ([...t].length > MAX_TITLE_CHARS) {
    throw fail('validation', 'A title can be at most 500 characters');
  }
  return t;
}

/** Mirrors `validate_body`: the trimmed Comment or a validation error. */
export function validateBody(body: string): string {
  const b = body.trim();
  if (!b) throw fail('validation', "A comment can't be blank");
  if ([...b].length > MAX_COMMENT_CHARS) {
    throw fail('validation', 'A comment can be at most 5000 characters');
  }
  return b;
}

/** Mirrors `validate_list_name`: returns the trimmed name or throws a validation error. */
export function validateListName(name: string): string {
  const n = name.trim();
  if (!n) throw fail('validation', 'A List needs a name');
  if (/[\n\r]/.test(n)) throw fail('validation', 'A List name must be a single line');
  if ([...n].length > MAX_LIST_NAME_CHARS) {
    throw fail('validation', 'A List name can be at most 60 characters');
  }
  return n;
}

/** Letters that do not decompose into a base letter plus a mark; mirrors `fold_char` in core. */
const FOLD_EXTRA: Record<string, string> = { đ: 'd', ø: 'o', ł: 'l', ı: 'i' };

/** Mirrors `mnemora_core::text::fold`: lowercase with accents removed. */
export function foldName(name: string): string {
  return [...name.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase()]
    .map((c) => FOLD_EXTRA[c] ?? c)
    .join('');
}

/** Mirrors `validate_emoji`: a few characters with no letters or spaces; blank means none. */
export function validateEmoji(emoji: string | null): string | null {
  const e = emoji?.trim();
  if (!e) return null;
  if ([...e].length > MAX_EMOJI_CHARS || /[\s\p{Cc}A-Za-z]/u.test(e)) {
    throw fail('validation', "That doesn't look like an emoji");
  }
  return e;
}

const DAY_MS = 86_400_000;

/** Mirrors `epoch_day`: days since 1970-01-01 of a real `YYYY-MM-DD` date, else null. */
export function epochDay(date: string): number | null {
  if (!/^\d{4}-\d{2}-\d{2}$/.test(date)) return null;
  const [y = 0, m = 0, d = 0] = date.split('-').map(Number);
  const at = new Date(Date.UTC(y, m - 1, d));
  at.setUTCFullYear(y); // years below 100 would otherwise mean 19xx
  const real = at.getUTCFullYear() === y && at.getUTCMonth() === m - 1 && at.getUTCDate() === d;
  return real && y >= 1 ? Math.round(at.getTime() / DAY_MS) : null;
}

/** Mirrors `is_time`: `HH:MM` on a 24-hour clock. */
export const isTime = (time: string): boolean => /^([01]\d|2[0-3]):[0-5]\d$/.test(time);

const checkClock = (local: LocalNow) => {
  if (epochDay(local.today) === null) throw fail('validation', 'Not a valid date');
  if (!isTime(local.now)) throw fail('validation', 'Not a valid time');
};

/**
 * Mirrors `resolve_when`: the Due date and time a pick means. A date is taken as given (past
 * ones are refused); a time without a date means today if still ahead, otherwise tomorrow.
 */
export function resolveWhen(
  date: string | null,
  time: string | null,
  local: LocalNow,
): [string | null, string | null] {
  checkClock(local);
  if (time !== null && !isTime(time)) throw fail('validation', 'Not a valid time');
  if (date !== null) {
    if (epochDay(date) === null) throw fail('validation', 'Not a valid date');
    if (date < local.today) throw fail('validation', 'That date is in the past');
    return [date, time];
  }
  if (time === null) return [null, null];
  return [time >= local.now ? local.today : addDays(local.today, 1), time];
}

/** Mirrors `reset_checklist`: every ticked Checklist item unticked. */
export const resetChecklist = (notes: string): string =>
  notes.replace(/^([^\S\n]*[-*+] )\[[xX]\]/gm, '$1[ ]');

/** Mirrors `RepeatRule::check`: the rule settled for storage, or a validation error. */
function checkRule(rule: RepeatRule): RepeatRule {
  const problem = ruleProblem(rule);
  if (problem) throw fail('validation', problem);
  return settleRule(rule);
}

/** Longest record of understood words, like `MAX_UNDERSTOOD_CHARS` in Rust. */
const MAX_UNDERSTOOD_CHARS = 4000;

/** Mirrors `validate_understood`: a JSON array of at most 4000 characters, or nothing. */
function validateUnderstood(understood: string | null | undefined): string | null {
  if (understood === null || understood === undefined) return null;
  let ok = [...understood].length <= MAX_UNDERSTOOD_CHARS;
  if (ok) {
    try {
      ok = Array.isArray(JSON.parse(understood));
    } catch {
      ok = false;
    }
  }
  if (!ok) throw fail('validation', 'That record of understood words is not valid');
  return understood;
}

/**
 * Mirrors `settle_when`: a time without a date means today if still ahead, otherwise tomorrow; a
 * Repeat without a date gives the first day it lands on; past dates are refused.
 */
function settleWhen(
  date: string | null,
  time: string | null,
  repeat: RepeatRule | null,
  local: LocalNow,
): [string | null, string | null, RepeatRule | null] {
  const rule = repeat ? checkRule(repeat) : null;
  if (date === null && rule) {
    checkClock(local);
    if (time !== null && !isTime(time)) throw fail('validation', 'Not a valid time');
    return [firstMatch(rule, local.today), time, rule];
  }
  const [d, t] = resolveWhen(date, time, local);
  return [d, t, rule];
}

/** A month or year rule that already keeps to a day of the month. */
const hasDay = (r: RepeatRule) => (r.freq === 'month' || r.freq === 'year') && (r.days ?? 0) !== 0;

/** The Task's Repeat, or none. */
function ruleOf(t: Task): RepeatRule | null {
  if (t.repeat_freq === null || t.repeat_every === null || t.repeat_mode === null) return null;
  return {
    freq: t.repeat_freq,
    every: t.repeat_every,
    days: t.repeat_days,
    mode: t.repeat_mode,
  };
}

/**
 * Mirrors `assign_when`: puts a When and Repeat on a Task and says whether anything changed. No
 * date means no time and no Repeat; a new date is the new anchor of a month or year Repeat unless
 * `keepDay` and the rule has a day already.
 */
function assignWhen(
  task: Task,
  date: string | null,
  time: string | null,
  rule: RepeatRule | null,
  keepDay: boolean,
): boolean {
  let next = rule;
  if (date === null) next = null;
  else if (next && !(keepDay && hasDay(next))) next = anchoredOn(next, date);
  const before = ruleOf(task);
  if (
    task.due_date === date &&
    task.due_time === time &&
    JSON.stringify(before) === JSON.stringify(next)
  ) {
    return false;
  }
  task.due_date = date;
  task.due_time = time;
  task.repeat_freq = next?.freq ?? null;
  task.repeat_every = next?.every ?? null;
  task.repeat_days = next?.days ?? null;
  task.repeat_mode = next?.mode ?? null;
  return true;
}

/**
 * Mirrors `in_day`: timed Tasks first by time; inside one time block the more urgent Priority
 * goes first; ties keep the manual order.
 */
function inDay(a: Task, b: Task): number {
  if (a.due_time !== null && b.due_time !== null && a.due_time !== b.due_time) {
    return a.due_time < b.due_time ? -1 : 1;
  }
  if ((a.due_time === null) !== (b.due_time === null)) return a.due_time === null ? 1 : -1;
  if (a.priority !== b.priority) return a.priority - b.priority;
  return byKey(a, b);
}
const byDateThenDay = (a: Task, b: Task) =>
  a.due_date === b.due_date ? inDay(a, b) : (a.due_date ?? '') < (b.due_date ?? '') ? -1 : 1;

/** Plain byte-order comparison of keys (what SQLite's default collation does). */
const byKey = (a: Task, b: Task) =>
  a.sort_key < b.sort_key ? -1 : a.sort_key > b.sort_key ? 1 : a.id < b.id ? -1 : 1;
const byListKey = (a: TodoList, b: TodoList) =>
  a.sort_key < b.sort_key ? -1 : a.sort_key > b.sort_key ? 1 : a.id < b.id ? -1 : 1;

/** A Task as the mock stores it: `deleted` marks a soft delete, which Undo clears. */
type Stored = Task & { deleted?: boolean; deleted_at?: number };
type StoredList = TodoList & { deleted?: boolean; deleted_at?: number };
type StoredComment = Comment & { deleted?: boolean; deleted_at?: number };

/**
 * `prefs` reads a saved Setting by its full key (`todo.group_today`), the way Rust reads the
 * `settings` table; the views follow the Preferences it returns.
 */
export function createTodoMock(prefs: (key: string) => unknown = () => undefined) {
  const all: Stored[] = [];
  const lists: StoredList[] = [];
  const comments: StoredComment[] = [];
  /** The change log, per Task: what History reads (the mock keeps it apart from the Tasks). */
  const logs = new Map<string, LogRecord[]>();
  /** What happened to each Task's Comments, for History (the mock keeps it apart from the Comments). */
  const commentLog: (CommentEvent & { taskId: string })[] = [];
  let seq = 0;
  // An event never reads as earlier than the one before it (an edit is stamped a millisecond ahead).
  const noteComment = (c: StoredComment, kind: CommentEvent['kind'], at = Date.now()) => {
    const before = commentLog.reduce((m, e) => Math.max(m, e.at), 0);
    commentLog.push({
      taskId: c.task_id,
      commentId: c.id,
      kind,
      at: Math.max(at, before),
      seq: ++seq,
      body: c.body,
    });
  };
  /** Every op recorded, in order: what a test reads to see what a command logged. */
  const ops: string[] = [];
  /** Mirrors `record_in`: a session keeps one record, and a `create` stays a `create`. */
  /**
   * Text fields an editor holds (Rust: `editing_hold`, scope = the field), as `id/field`, with the
   * text a remote change left waiting and what the field said when it first had to wait.
   */
  const held = new Set<string>();
  const waiting = new Map<string, { base: string; text: string }>();
  const HELD_FIELDS = ['title', 'notes'] as const;
  const record = (
    t: Stored,
    op: LogRecord['op'],
    opts: { session?: string; deletedAt?: number; skipped?: boolean } = {},
  ) => {
    const { deleted: _d, deleted_at: _a, comment_count: _c, ...rest } = t;
    const snapshot = {
      ...copy(rest),
      deleted_at: opts.deletedAt ?? null,
      // A Skip is a tick marked so History can tell it from completing an occurrence.
      ...(opts.skipped ? { skipped: true } : {}),
    };
    const at = Date.now();
    const session = opts.session ?? null;
    const records = logs.get(t.id) ?? [];
    logs.set(t.id, records);
    const same = session === null ? undefined : records.find((r) => r.session === session);
    if (same) {
      same.snapshot = snapshot;
      same.at = at;
      if (same.op !== 'create') same.op = op;
      return;
    }
    records.push({ op, session, snapshot, at, seq: ++seq });
    ops.push(op);
  };
  const listLabel = (id: string | null) => {
    if (id === null) return '📥 Inbox';
    const list = lists.find((l) => l.id === id);
    return list ? [list.emoji, list.name].filter(Boolean).join(' ') : 'a deleted List';
  };
  const findComment = (id: unknown) => comments.find((c) => c.id === id && !c.deleted);
  const commentMissing = () => fail('not_found', 'That comment no longer exists');
  const wireComment = (c: StoredComment): Comment => {
    const { deleted: _deleted, deleted_at: _at, ...comment } = c;
    return comment;
  };
  const countComments = (taskId: string) =>
    comments.filter((c) => c.task_id === taskId && !c.deleted).length;
  const live = () => all.filter((t) => !t.deleted);
  const find = (id: unknown) => live().find((t) => t.id === id);
  const missing = () => fail('not_found', 'That Task no longer exists');
  const listMissing = () => fail('not_found', 'That List no longer exists');
  const liveLists = () => lists.filter((l) => !l.deleted).sort(byListKey);
  const findList = (id: unknown) => lists.find((l) => l.id === id && !l.deleted);
  const nameTaken = (name: string, except?: string) =>
    lists.some((l) => !l.deleted && l.id !== except && foldName(l.name) === foldName(name));
  const taken = (name: string) => fail('validation', `There’s already a List called ${name}`);
  const openIn = (listId: string | null) =>
    live()
      .filter((t) => t.list_id === listId && t.state === 'open')
      .sort(byKey);
  const openDated = () => live().filter((t) => t.state === 'open' && t.due_date !== null);
  const view = (): ViewPrefs => readPrefs(prefs);
  /** Mirrors `ordered_lists`: live Lists with their counts, in the order the sort says. */
  const orderedLists = (sort: ViewPrefs['lists_sort']) =>
    sortLists(
      liveLists().map((l) => ({
        list: wireList(l),
        open_count: openIn(l.id).length,
        task_count: live().filter((t) => t.list_id === l.id).length,
      })),
      sort,
    );
  const neighbourKey = (id: unknown, self: unknown, kind: 'task' | 'list'): string | null => {
    if (id === null || id === undefined || id === self) return null;
    const found =
      kind === 'task' ? all.find((t) => t.id === id) : lists.find((l) => l.id === id && !l.deleted);
    if (!found) throw kind === 'task' ? missing() : listMissing();
    return found.sort_key;
  };
  /** The greatest key below / least key above `key` among every row, deleted ones too. */
  const keysAround = (rows: { sort_key: string }[]) => ({
    before: (key: string) =>
      rows.reduce<string | null>(
        (best, r) => (r.sort_key < key && (best === null || r.sort_key > best) ? r.sort_key : best),
        null,
      ),
    following: (key: string) =>
      rows.reduce<string | null>(
        (best, r) => (r.sort_key > key && (best === null || r.sort_key < best) ? r.sort_key : best),
        null,
      ),
  });
  /** Mirrors `apply`: `assignWhen`, then the stamp and the change-log record. */
  const applyWhen = (
    task: Stored,
    date: string | null,
    time: string | null,
    rule: RepeatRule | null,
    keepDay: boolean,
  ): boolean => {
    if (!assignWhen(task, date, time, rule, keepDay)) return false;
    task.updated_at = Date.now();
    record(task, 'update');
    return true;
  };
  /** A Task without the mock's own flag, like the wire shape, with its counts and parent's title. */
  const wire = (t: Stored): Task => {
    const { deleted: _deleted, deleted_at: _at, ...task } = t;
    const kids = live().filter((k) => k.parent_id === t.id);
    const parent = t.parent_id === null ? undefined : find(t.parent_id);
    return {
      ...task,
      comment_count: countComments(t.id),
      child_total: kids.length,
      child_done: kids.filter((k) => k.state !== 'open').length,
      parent_title: parent?.title ?? null,
    };
  };
  /** Every Sub-task below a Task at any depth (parents first); `pool` says which rows count. */
  const below = (id: string, pool: Stored[] = live()): Stored[] => {
    const seen = new Set([id]);
    const out: Stored[] = [];
    let level = [id];
    while (level.length > 0) {
      const next: string[] = [];
      for (const parent of level) {
        for (const child of pool.filter((t) => t.parent_id === parent).sort(byKey)) {
          if (seen.has(child.id)) continue;
          seen.add(child.id);
          out.push(child);
          next.push(child.id);
        }
      }
      level = next;
    }
    return out;
  };
  /** The Task's live ancestors, nearest first (a cycle cannot loop it). */
  const above = (task: Stored): Stored[] => {
    const out: Stored[] = [];
    const seen = new Set([task.id]);
    for (let p = task.parent_id === null ? undefined : find(task.parent_id); p; ) {
      if (seen.has(p.id)) break;
      seen.add(p.id);
      out.push(p);
      p = p.parent_id === null ? undefined : find(p.parent_id);
    }
    return out;
  };
  /** Mirrors `has_live_parent`. */
  const hasLiveParent = (t: Stored) => t.parent_id !== null && find(t.parent_id) !== undefined;
  /** Mirrors `closed_under`: the closed Tasks hanging below `open` through other closed ones. */
  const closedUnder = (open: Stored[]): Stored[] => {
    const seen = new Set(open.map((t) => t.id));
    const out: Stored[] = [];
    let level = open.map((t) => t.id);
    while (level.length > 0) {
      const next: string[] = [];
      for (const t of live()
        .filter((c) => c.parent_id !== null && level.includes(c.parent_id) && c.state !== 'open')
        .sort(byKey)) {
        if (seen.has(t.id)) continue;
        seen.add(t.id);
        out.push(t);
        next.push(t.id);
      }
      level = next;
    }
    return out;
  };
  /** Mirrors `nest_groups`: each group's Tasks in tree order. */
  const nestGroups = <G extends { tasks: Task[] }>(groups: G[]): G[] => {
    for (const g of groups) g.tasks = nestTasks(g.tasks);
    return groups;
  };
  /**
   * Mirrors `cascade_stamp` / `delete_stamp`: `now`, moved on while a Sub-task below already has
   * that very time in `field`, so Undo can tell what went with the Task by its time.
   */
  const freeStamp = (root: Stored, now: number, field: 'closed_at' | 'deleted_at'): number => {
    const sub = below(root.id, field === 'deleted_at' ? all : live());
    let stamp = now;
    while (sub.some((t) => t[field] === stamp)) stamp += 1;
    return stamp;
  };
  /** Marks the Task's newest log record with how many Sub-tasks its tick took along (History says so). */
  const noteCascade = (task: Stored, n: number) => {
    const recs = logs.get(task.id);
    const last = recs?.[recs.length - 1];
    if (last && n > 0) last.snapshot.cascaded = n;
  };
  /** Mirrors `close_open_descendants`: returns how many it closed. */
  const closeBelow = (root: Stored, state: 'done' | 'wont', now: number): number => {
    let closed = 0;
    for (const t of below(root.id)) {
      if (t.state !== 'open') continue;
      t.state = state;
      t.closed_at = t.updated_at = now;
      record(t, 'tick');
      closed += 1;
    }
    return closed;
  };
  /** Mirrors `reset_below`: Sub-tasks back to open. */
  const resetBelow = (root: Stored, now: number) => {
    for (const t of below(root.id)) {
      if (t.state === 'open') continue;
      t.state = 'open';
      t.closed_at = null;
      t.updated_at = now;
      record(t, 'tick');
    }
  };
  /** Mirrors `roll_below`: done copies of the Sub-tasks under the occurrence, then the live ones reopen. */
  const rollBelow = (parent: Stored, occurrence: Stored, due: string, now: number) => {
    const copyOf = new Map([[parent.id, occurrence.id]]);
    for (const t of below(parent.id)) {
      const id = occurrenceId(t.id, due);
      const copied: Stored = {
        ...t,
        id,
        repeat_freq: null,
        repeat_every: null,
        repeat_days: null,
        repeat_mode: null,
        repeat_of: t.id,
        understood: null,
        parent_id: (t.parent_id && copyOf.get(t.parent_id)) || null,
        collapsed: false,
        created_at: now,
        updated_at: now,
      };
      const had = all.findIndex((x) => x.id === id);
      if (had >= 0) all[had] = { ...copied, deleted: false, deleted_at: undefined };
      else all.push(copied);
      record(all.find((x) => x.id === id) as Stored, had >= 0 ? 'restore' : 'create');
      copyOf.set(t.id, id);
      if (t.state !== 'open') {
        t.state = 'open';
        t.closed_at = null;
        t.updated_at = now;
        record(t, 'tick');
      }
    }
  };
  /** Mirrors `unroll_below`: takes back a roll when the occurrence is reopened. */
  const unrollBelow = (occurrence: Stored, now: number) => {
    for (const copied of below(occurrence.id)) {
      const origin = copied.repeat_of === null ? undefined : find(copied.repeat_of);
      if (origin) {
        const byRoll = copied.closed_at === occurrence.closed_at;
        const state = byRoll ? 'open' : copied.state;
        const closedAt = byRoll ? null : copied.closed_at;
        if (origin.state !== state || origin.closed_at !== closedAt) {
          origin.state = state;
          origin.closed_at = closedAt;
          origin.updated_at = now;
          record(origin, 'tick');
        }
      }
      copied.deleted = true;
      copied.deleted_at = now;
      record(copied, 'delete', { deletedAt: now });
    }
  };
  /**
   * Mirrors `unreset_below`: the Undo of a Skip brings back the Sub-tasks the skip reopened, in the
   * state they had before. Only when the Task's newest record is that skip.
   */
  const unresetBelow = (task: Stored, now: number) => {
    const log = logs.get(task.id) ?? [];
    const skip = log[log.length - 1];
    if (!skip || skip.snapshot.skipped !== true) return;
    for (const t of below(task.id)) {
      if (t.state !== 'open') continue;
      const recs = logs.get(t.id) ?? [];
      const prior = recs[recs.length - 2];
      const last = recs[recs.length - 1];
      if (!prior || !last || last.op !== 'tick') continue;
      if (last.snapshot.updated_at !== skip.snapshot.updated_at) continue;
      const state = prior.snapshot.state;
      if (state !== 'done' && state !== 'wont') continue;
      t.state = state;
      t.closed_at = (prior.snapshot.closed_at as number | null) ?? null;
      t.updated_at = now;
      record(t, 'tick');
    }
  };
  /** Mirrors `reopen_in` plus the Sub-task rules: ancestors come back with a Sub-task; `cascade` brings back what closed with it. */
  const reopenPlain = (task: Stored, cascade: boolean): Task => {
    const closedAt = task.closed_at;
    const now = Date.now();
    task.state = 'open';
    task.closed_at = null;
    task.updated_at = now;
    record(task, 'tick');
    for (const ancestor of above(task)) {
      if (ancestor.state === 'open') continue;
      ancestor.state = 'open';
      ancestor.closed_at = null;
      ancestor.updated_at = now;
      record(ancestor, 'tick');
    }
    if (cascade && closedAt !== null) {
      for (const t of below(task.id)) {
        if (t.state === 'open' || t.closed_at !== closedAt) continue;
        t.state = 'open';
        t.closed_at = null;
        t.updated_at = now;
        record(t, 'tick');
      }
    }
    return copy(wire(task));
  };
  /** Skip to the next date: a `tick` marked skipped (Won't do on a repeating Task does the same). */
  const skip = (id: string, local: LocalNow): Task => {
    checkClock(local);
    const task = find(id);
    if (!task) throw missing();
    if (task.state !== 'open') throw fail('validation', 'That Task is already closed');
    const rule = ruleOf(task);
    if (!rule) throw fail('validation', 'Only a repeating Task can be skipped');
    const next = nextDue(rule, task.due_date ?? local.today, local.today);
    if (next === null) throw fail('validation', 'That repeat runs past the year 9999');
    task.due_date = next;
    task.updated_at = Date.now();
    record(task, 'tick', { skipped: true });
    resetBelow(task, task.updated_at);
    return copy(wire(task));
  };
  const wireList = (l: StoredList): TodoList => {
    const { deleted: _deleted, deleted_at: _at, ...list } = l;
    return list;
  };

  return {
    /** A live Comment's text (the Attachments mock asks, to keep a text-less Comment's last file). */
    commentBody: (id: string) => findComment(id)?.body,

    handles: (cmd: string) => cmd.startsWith('todo_') || cmd === 'activity_item',

    /** Whether an `editing_*` call is about a Task (the Journal takes the rest). */
    handlesEditing: (cmd: string, a: Record<string, unknown>) =>
      cmd.startsWith('editing_') && a.entity === 'todo_task',

    /** Set by the IPC mock: a held change was merged when its editor let go. */
    onRemoteChange: undefined as (() => void) | undefined,
    /**
     * Set by the IPC mock: a held change and the person's own typing clashed when the editor let
     * go. The typing shows; the Conflict keeps the other text, as in Rust.
     */
    onHeldClash: undefined as
      | ((c: {
          task: Stored;
          field: 'title' | 'notes';
          base: string;
          showing: string;
          other: string;
        }) => void)
      | undefined,
    /** The change-log ops recorded so far, oldest first: a test seam, not a command. */
    ops: (): readonly string[] => ops,

    /**
     * What Sync does when another device made a List with the same name: that one is older, so it
     * survives with this List's Tasks added at its end, and this List goes. Returns the event the
     * app emits (none when there is no such List). A browser-only simulation, not a command.
     */
    simulateMerge(name: string | undefined, device: string): TodoListsMergedEvent | null {
      const loser = liveLists().find(
        (l) => name === undefined || foldName(l.name) === foldName(name),
      );
      if (!loser) return null;
      const now = Date.now();
      const survivor: StoredList = {
        id: crypto.randomUUID(),
        name: loser.name,
        emoji: null,
        sort_key: loser.sort_key,
        task_sort: 'manual',
        group_by: 'none',
        created_at: now,
        updated_at: now,
      };
      lists.push(survivor);
      for (const task of live().filter((t) => t.list_id === loser.id)) {
        task.list_id = survivor.id;
        task.updated_at = now;
        record(task, 'move');
      }
      loser.deleted = true;
      loser.updated_at = now;
      return {
        from_id: loser.id,
        from_name: loser.name,
        into_id: survivor.id,
        into_name: survivor.name,
        device,
      };
    },

    /**
     * Sync's view of the data (mock-sync-merge.ts): every List, Task and Comment as the fields the
     * merge knows, deleted ones too. A browser-only seam, not a command.
     */
    exportDocs(): Doc[] {
      const gone = (x: { deleted?: boolean; deleted_at?: number; updated_at: number }) =>
        x.deleted ? (x.deleted_at ?? x.updated_at) : null;
      return [
        ...lists.map((l) => ({
          entity: 'list' as const,
          id: l.id,
          values: {
            name: l.name,
            emoji: l.emoji,
            sort_key: l.sort_key,
            created_at: l.created_at,
            deleted_at: gone(l),
          },
        })),
        ...all.map((t) => ({
          entity: 'task' as const,
          id: t.id,
          values: {
            list_id: t.list_id,
            title: t.title,
            notes: t.notes,
            due_date: t.due_date,
            due_time: t.due_time,
            repeat_freq: t.repeat_freq,
            repeat_every: t.repeat_every,
            repeat_days: t.repeat_days,
            repeat_mode: t.repeat_mode,
            repeat_of: t.repeat_of,
            understood: t.understood,
            priority: t.priority,
            state: t.state,
            closed_at: t.closed_at,
            sort_key: t.sort_key,
            parent_id: t.parent_id,
            collapsed: t.collapsed,
            created_at: t.created_at,
            deleted_at: gone(t),
          },
        })),
        ...comments.map((c) => ({
          entity: 'comment' as const,
          id: c.id,
          values: {
            body: c.body,
            edited: c.edited,
            task_id: c.task_id,
            created_at: c.created_at,
            deleted_at: gone(c),
          },
        })),
      ];
    },

    /**
     * Takes in what a sync merged: the fields of these docs that differ from here are written, and
     * unknown ones are made. True when anything changed. A browser-only seam, not a command.
     */
    importDocs(docs: Doc[]): boolean {
      const now = Date.now();
      let changed = false;
      const write = (row: Record<string, unknown>, values: Record<string, unknown>) => {
        let touched = false;
        for (const [k, value] of Object.entries(values)) {
          if (k === 'deleted_at') {
            const gone = value !== null && value !== undefined;
            if (gone !== (row.deleted === true) || (gone && row.deleted_at !== value)) {
              row.deleted = gone;
              row.deleted_at = gone ? (value as number) : undefined;
              touched = true;
            }
          } else if (row[k] !== value) {
            row[k] = value;
            touched = true;
          }
        }
        if (touched) row.updated_at = now;
        changed ||= touched;
        return touched;
      };
      for (const d of docs.filter((x) => x.entity === 'list')) {
        const row = lists.find((l) => l.id === d.id);
        if (row) write(row as unknown as Record<string, unknown>, d.values);
        else {
          const fresh = {
            id: d.id,
            emoji: null,
            task_sort: 'manual',
            group_by: 'none',
            updated_at: now,
          };
          lists.push(fresh as unknown as StoredList);
          write(lists[lists.length - 1] as unknown as Record<string, unknown>, d.values);
        }
      }
      for (const d of docs.filter((x) => x.entity === 'task')) {
        const row = all.find((t) => t.id === d.id);
        if (row) {
          // A field an editor holds waits for it to let go; the other fields refresh now.
          const values = { ...d.values };
          for (const f of HELD_FIELDS) {
            const key = `${row.id}/${f}`;
            if (!held.has(key) || !(f in values)) continue;
            const text = String(values[f]);
            const pending = waiting.get(key);
            if (pending) pending.text = text;
            else if (row[f] !== text) waiting.set(key, { base: row[f], text });
            delete values[f];
          }
          if (write(row as unknown as Record<string, unknown>, values))
            record(row, row.deleted ? 'delete' : 'update', { deletedAt: row.deleted_at });
          continue;
        }
        const fresh = {
          id: d.id,
          repeat_freq: null,
          repeat_every: null,
          repeat_days: null,
          repeat_mode: null,
          repeat_of: null,
          understood: null,
          comment_count: 0,
          parent_id: null,
          collapsed: false,
          depth: 0,
          child_done: 0,
          child_total: 0,
          parent_title: null,
          updated_at: now,
        } as unknown as Stored;
        all.push(fresh);
        write(fresh as unknown as Record<string, unknown>, d.values);
        record(fresh, 'create');
      }
      for (const d of docs.filter((x) => x.entity === 'comment')) {
        const row = comments.find((c) => c.id === d.id);
        if (row) write(row as unknown as Record<string, unknown>, d.values);
        else {
          const fresh = { id: d.id, updated_at: now } as unknown as StoredComment;
          comments.push(fresh);
          write(fresh as unknown as Record<string, unknown>, d.values);
        }
      }
      return changed;
    },

    handle(cmd: string, a: Record<string, unknown>): unknown {
      switch (cmd) {
        case 'editing_hold':
          held.add(`${a.entityId}/${a.scope}`);
          return null;
        case 'editing_release': {
          const key = `${a.entityId}/${a.scope}`;
          held.delete(key);
          const pending = waiting.get(key);
          waiting.delete(key);
          const row = find(a.entityId);
          const field = HELD_FIELDS.find((f) => f === a.scope);
          if (!pending || !row || !field) return null;
          // Rust (held.rs, texts.rs): the three-way merge of what waited and what was typed since.
          const typed = row[field];
          const merged =
            typed === pending.base
              ? pending.text
              : textOf(textMerge(pending.base, pending.text, typed));
          if (merged !== typed) {
            row[field] = merged;
            row.updated_at = Date.now();
            record(row, 'update');
            this.onRemoteChange?.();
          }
          // On a clash the typing shows (it is the newer) and the other text becomes a Conflict.
          if (typed !== pending.base && merged !== pending.text && typed !== pending.text)
            if (textMerge(pending.base, pending.text, typed).some((p) => 'clash' in p))
              this.onHeldClash?.({
                task: row,
                field,
                base: pending.base,
                showing: merged,
                other: pending.text,
              });
          return null;
        }
        case 'todo_inbox': {
          const local = a.local as LocalNow;
          checkClock(local);
          const p = view();
          const cmp = compareTasks(p.inbox_sort);
          const shown = openIn(null);
          const groups = groupTasks(
            [...shown, ...closedUnder(shown)].map(wire),
            p.group_inbox,
            { lists: liveLists().map(wireList), today: local.today },
            cmp,
          );
          const undated = live().filter(
            (t) => t.state === 'open' && t.list_id !== null && t.due_date === null,
          );
          const inLists = [...undated, ...closedUnder(undated)].map(wire).sort(cmp);
          if (inLists.length > 0) {
            groups.push({ key: { kind: 'no_date_in_list' }, adopt: [], tasks: inLists });
          }
          nestGroups(groups);
          const inbox: InboxView = { group_by: p.group_inbox, sort: p.inbox_sort, groups };
          return copy(inbox);
        }
        case 'todo_task_create': {
          const title = validateTitle(a.title as string);
          const listId = (a.listId as string | null | undefined) ?? null;
          const when = (a.when as NewWhen | null | undefined) ?? null;
          const details = (a.details as NewTaskDetails | null | undefined) ?? null;
          const notes = details?.notes ?? '';
          if ([...notes].length > 100_000) {
            throw fail('validation', 'Notes can be at most 100,000 characters');
          }
          const priority = details?.priority ?? 4;
          if (!Number.isInteger(priority) || priority < 1 || priority > 4) {
            throw fail('validation', 'Priority is 1 to 4');
          }
          const understood = validateUnderstood(details?.understood);
          let dueDate: string | null = null;
          let dueTime: string | null = null;
          let rule: RepeatRule | null = null;
          if (when) {
            [dueDate, dueTime, rule] = settleWhen(
              when.date,
              when.time,
              details?.repeat ?? null,
              when.local,
            );
          } else if (details?.repeat) {
            throw fail('validation', 'A Repeat needs a date');
          }
          const parent = details?.parent_id ? find(details.parent_id) : undefined;
          if (details?.parent_id && !parent) throw missing();
          if (!parent && listId !== null && !findList(listId)) throw listMissing();
          const now = Date.now();
          const last = all.reduce<string | null>(
            (max, t) => (max === null || t.sort_key > max ? t.sort_key : max),
            null,
          );
          const task: Task = {
            id: crypto.randomUUID(),
            // A Sub-task takes its parent's List, whatever List was named.
            list_id: parent ? parent.list_id : listId,
            title,
            notes,
            due_date: null,
            due_time: null,
            repeat_freq: null,
            repeat_every: null,
            repeat_days: null,
            repeat_mode: null,
            priority,
            state: 'open',
            closed_at: null,
            repeat_of: null,
            understood,
            sort_key: keyAfter(last),
            created_at: now,
            updated_at: now,
            comment_count: 0,
            parent_id: parent?.id ?? null,
            collapsed: false,
            depth: 0,
            child_done: 0,
            child_total: 0,
            parent_title: null,
          };
          assignWhen(task, dueDate, dueTime, rule, false);
          all.push(task);
          record(task, 'create');
          return copy(wire(task));
        }
        case 'todo_task_complete': {
          const local = a.local as LocalNow;
          checkClock(local);
          const task = find(a.id);
          if (!task) throw missing();
          if (task.state !== 'open') throw fail('validation', 'That Task is already closed');
          const rule = ruleOf(task);
          if (rule) {
            const due = task.due_date ?? local.today;
            const next = nextDue(rule, due, local.today);
            if (next === null) throw fail('validation', 'That repeat runs past the year 9999');
            const now = freeStamp(task, Date.now(), 'closed_at');
            // The parent's tick is the decision for its Sub-tasks: all close, then roll.
            const cascaded = closeBelow(task, 'done', now);
            const occurrence: Stored = {
              ...task,
              id: occurrenceId(task.id, due),
              repeat_freq: null,
              repeat_every: null,
              repeat_days: null,
              repeat_mode: null,
              state: 'done',
              closed_at: now,
              repeat_of: task.id,
              understood: null,
              created_at: now,
              updated_at: now,
            };
            all.push(occurrence);
            record(occurrence, 'create');
            for (const c of comments.filter((c) => c.task_id === task.id))
              c.task_id = occurrence.id;
            task.notes = resetChecklist(task.notes);
            task.due_date = next;
            task.updated_at = now;
            record(task, 'tick');
            rollBelow(task, occurrence, due, now);
            const done: Completion = {
              task: wire(task),
              occurrence: wire(occurrence),
              cascaded,
            };
            return copy(done);
          }
          const now = freeStamp(task, Date.now(), 'closed_at');
          task.state = 'done';
          task.closed_at = task.updated_at = now;
          record(task, 'tick');
          const cascaded = closeBelow(task, 'done', now);
          noteCascade(task, cascaded);
          const done: Completion = { task: wire(task), occurrence: null, cascaded };
          return copy(done);
        }
        case 'todo_task_skip':
          return skip(a.id as string, a.local as LocalNow);
        case 'todo_done': {
          const local = a.local as LocalNow;
          checkClock(local);
          const before = (a.before as string | null | undefined) ?? null;
          if (before !== null && epochDay(before) === null) {
            throw fail('validation', 'Not a valid date');
          }
          const size = Math.min(Math.max(Number(a.days) || 1, 1), 60);
          const dayOf = (ms: number) =>
            new Date(ms + local.offset_min * 60_000).toISOString().slice(0, 10);
          const doneTasks = live().filter(
            (t) => (t.state === 'done' || t.state === 'wont') && t.closed_at !== null,
          );
          const found = [...new Set(doneTasks.map((t) => dayOf(t.closed_at as number)))]
            .filter((d) => before === null || d < before)
            .sort()
            .reverse();
          const kept = found.slice(0, size);
          const newestFirst = (x: Task, y: Task) =>
            (y.closed_at as number) - (x.closed_at as number) || (x.sort_key < y.sort_key ? 1 : -1);
          const view: DoneView = {
            days: kept.map((date) => ({
              date,
              tasks: doneTasks
                .filter((t) => dayOf(t.closed_at as number) === date)
                .sort(newestFirst)
                .map(wire),
            })),
            next_cursor: found.length > size ? (kept[kept.length - 1] ?? null) : null,
          };
          return copy(view);
        }
        case 'todo_task_reopen': {
          const task = find(a.id);
          if (!task) throw missing();
          if (task.state === 'open') throw fail('validation', 'That Task is already open');
          if (task.repeat_of !== null && task.state === 'done') {
            // Mirrors `rewind`: only the latest occurrence, and only while its Task is open.
            const parent = find(task.repeat_of);
            if (!parent) {
              throw fail(
                'validation',
                "This Task was deleted, so its past occurrences can't be reopened",
              );
            }
            // The newest by closing time; copies made in the same millisecond go by creation.
            const latest = live()
              .filter((t) => t.repeat_of === parent.id && t.state === 'done')
              .reduce<Stored | null>(
                (best, t) =>
                  !best || (t.closed_at as number) >= (best.closed_at as number) ? t : best,
                null,
              );
            if (latest?.id !== task.id) {
              throw fail('validation', 'Only the latest occurrence can be reopened');
            }
            if (parent.state !== 'open') {
              throw fail(
                'validation',
                "This Task has changed since, so the occurrence can't be reopened",
              );
            }
            unrollBelow(task, Date.now());
            for (const c of comments.filter((c) => c.task_id === task.id)) c.task_id = parent.id;
            if (parent.notes === resetChecklist(task.notes)) parent.notes = task.notes;
            parent.due_date = task.due_date;
            parent.due_time = task.due_time;
            parent.updated_at = Date.now();
            record(parent, 'tick');
            task.deleted = true;
            record(task, 'delete', { deletedAt: Date.now() });
            return copy(wire(parent));
          }
          return reopenPlain(task, false);
        }
        case 'todo_task_reopen_cascade': {
          const task = find(a.id);
          if (!task) throw missing();
          if (task.state === 'open') throw fail('validation', 'That Task is already open');
          // A repeating Task's occurrence is rewound (reopen); only a plain Task takes its Sub-tasks back.
          if (task.repeat_of !== null) return this.handle('todo_task_reopen', a);
          return reopenPlain(task, true);
        }
        case 'todo_task_tree_counts': {
          if (!find(a.id)) throw missing();
          const sub = below(a.id as string);
          const counts: TreeCounts = {
            descendants: sub.length,
            open: sub.filter((t) => t.state === 'open').length,
          };
          return copy(counts);
        }
        case 'todo_task_children': {
          if (!find(a.id)) throw missing();
          return copy(
            live()
              .filter((t) => t.parent_id === a.id)
              .sort(byKey)
              .map(wire),
          );
        }
        case 'todo_task_set_collapsed': {
          const task = find(a.id);
          if (!task) throw missing();
          if (task.collapsed !== a.collapsed) {
            task.collapsed = a.collapsed as boolean;
            task.updated_at = Date.now();
            record(task, 'update');
          }
          return copy(wire(task));
        }
        case 'todo_task_reparent': {
          const task = find(a.id);
          if (!task) throw missing();
          const parentId = (a.parentId as string | null | undefined) ?? null;
          const parent = parentId === null ? null : (find(parentId) ?? null);
          if (parentId !== null && !parent) throw missing();
          if (parent && (parent.id === task.id || below(task.id).some((d) => d.id === parent.id))) {
            throw fail('validation', "A Task can't go under itself or one of its own Sub-tasks");
          }
          const around = keysAround(all);
          const key = placeKey(
            neighbourKey(a.before, task.id, 'task'),
            neighbourKey(a.after, task.id, 'task'),
            around.before,
            around.following,
          );
          let changed = false;
          if (key !== null && key !== task.sort_key) {
            task.sort_key = key;
            changed = true;
          }
          const parentChanged = task.parent_id !== (parent?.id ?? null);
          task.parent_id = parent?.id ?? null;
          const listChanged = parent !== null && parent.list_id !== task.list_id;
          if (parent) task.list_id = parent.list_id;
          if (!(changed || parentChanged || listChanged)) return copy(wire(task));
          const now = Date.now();
          task.updated_at = now;
          record(task, listChanged ? 'move' : 'update');
          if (listChanged) {
            for (const d of below(task.id)) {
              if (d.list_id === task.list_id) continue;
              d.list_id = task.list_id;
              d.updated_at = now;
              record(d, 'move');
            }
          }
          return copy(wire(task));
        }
        case 'todo_task_move': {
          const task = find(a.id);
          if (!task) throw missing();
          const listId = (a.listId as string | null | undefined) ?? null;
          if (listId !== null && !findList(listId)) throw listMissing();
          if (task.list_id !== listId) {
            if (hasLiveParent(task)) {
              throw fail('validation', 'A Sub-task stays in its parent’s List');
            }
            const now = Date.now();
            task.list_id = listId;
            task.updated_at = now;
            record(task, 'move');
            for (const d of below(task.id)) {
              d.list_id = listId;
              d.updated_at = now;
              record(d, 'move');
            }
          }
          return copy(wire(task));
        }
        case 'todo_task_set_when': {
          const task = find(a.id);
          if (!task) throw missing();
          const pickedDate = (a.date as string | null) ?? null;
          const pickedTime = (a.time as string | null) ?? null;
          const picked = (a.repeat as RepeatRule | null | undefined) ?? null;
          // Mirrors `set_when`: the Task's own date and time may stay, past or not.
          const kept =
            pickedDate !== null && task.due_date === pickedDate && task.due_time === pickedTime;
          if (kept) checkClock(a.local as LocalNow);
          const [date, time, rule] = kept
            ? [pickedDate, pickedTime, picked && checkRule(picked)]
            : settleWhen(pickedDate, pickedTime, picked, a.local as LocalNow);
          if (task.state !== 'open') throw fail('validation', 'That Task is already closed');
          applyWhen(task, date, time, rule, task.due_date === date);
          return copy(wire(task));
        }
        case 'todo_parse': {
          const request = a.request as ParseRequest;
          const refs = liveLists().map((l) => ({ id: l.id, name: l.name }));
          return copy(parseText(request, refs, foldName));
        }
        case 'todo_task_quick_edit':
        case 'todo_task_quick_edit_undo': {
          const restoring = cmd === 'todo_task_quick_edit_undo';
          const edit = a.edit as QuickEdit;
          const title = validateTitle(edit.title);
          if (!Number.isInteger(edit.priority) || edit.priority < 1 || edit.priority > 4) {
            throw fail('validation', 'Priority is 1 to 4');
          }
          const understood = validateUnderstood(edit.understood);
          const wanted = edit.repeat ? checkRule(edit.repeat) : null;
          const task = find(a.id);
          if (!task) throw missing();
          const same =
            task.due_date === edit.due_date &&
            task.due_time === edit.due_time &&
            JSON.stringify(ruleOf(task)) === JSON.stringify(wanted);
          if (
            (!same || task.priority !== edit.priority || task.list_id !== edit.list_id) &&
            task.state !== 'open'
          ) {
            throw fail('validation', 'That Task is already closed');
          }
          if (edit.list_id !== null && !findList(edit.list_id)) throw listMissing();
          const before = JSON.stringify(task);
          let when: [string | null, string | null, RepeatRule | null] | null = null;
          if (!same) {
            if (restoring) {
              if (edit.due_date !== null && epochDay(edit.due_date) === null) {
                throw fail('validation', 'Not a valid date');
              }
              if (edit.due_time !== null && !isTime(edit.due_time)) {
                throw fail('validation', 'Not a valid time');
              }
              when = [edit.due_date, edit.due_time, wanted];
            } else {
              when = settleWhen(edit.due_date, edit.due_time, edit.repeat, a.local as LocalNow);
            }
          }
          task.title = title;
          task.priority = edit.priority;
          task.list_id = edit.list_id;
          task.understood = understood;
          if (when) {
            assignWhen(task, when[0], when[1], when[2], task.due_date === when[0] || restoring);
          }
          if (JSON.stringify(task) !== before) {
            task.updated_at = Date.now();
            record(task, 'update');
          }
          return copy(wire(task));
        }
        case 'todo_tasks_restore_when': {
          const changes = a.changes as DueChange[];
          for (const c of changes) {
            if (c.due_date !== null && epochDay(c.due_date) === null) {
              throw fail('validation', 'Not a valid date');
            }
            if (c.due_time !== null && !isTime(c.due_time)) {
              throw fail('validation', 'Not a valid time');
            }
            if (c.due_time !== null && c.due_date === null) {
              throw fail('validation', 'A time needs a date');
            }
          }
          const rules = changes.map((c) => (c.repeat ? checkRule(c.repeat) : null));
          const restored: Task[] = [];
          changes.forEach((c, i) => {
            const task = find(c.id);
            if (!task) return;
            unresetBelow(task, Date.now());
            applyWhen(task, c.due_date, c.due_time, rules[i] ?? null, true);
            restored.push(wire(task));
          });
          return copy(restored);
        }
        case 'todo_tasks_move_overdue': {
          const local = a.local as LocalNow;
          const [date, time, rule] = settleWhen(
            (a.date as string | null) ?? null,
            (a.time as string | null) ?? null,
            (a.repeat as RepeatRule | null) ?? null,
            local,
          );
          let moved = 0;
          for (const task of openDated().filter((t) => (t.due_date as string) < local.today)) {
            const changed =
              date === null
                ? applyWhen(task, null, null, null, false)
                : applyWhen(task, date, time ?? task.due_time, rule ?? ruleOf(task), false);
            if (changed) moved += 1;
          }
          const done: Rescheduled = { moved, date };
          return copy(done);
        }
        case 'todo_today': {
          const local = a.local as LocalNow;
          checkClock(local);
          const p = view();
          const dated = openDated();
          const overdue = dated
            .filter((t) => (t.due_date as string) < local.today)
            .sort(byDateThenDay);
          const tasks = dated.filter((t) => t.due_date === local.today);
          const start = (epochDay(local.today) as number) * DAY_MS - local.offset_min * 60_000;
          const done = live()
            .filter(
              (t) =>
                t.state === 'done' &&
                t.closed_at !== null &&
                t.closed_at >= start &&
                t.closed_at < start + DAY_MS,
            )
            .sort((x, y) => (x.closed_at as number) - (y.closed_at as number) || byKey(x, y));
          // Priority groups only mean something when a Task has a Priority.
          const by: GroupBy =
            p.group_today === 'priority' && tasks.every((t) => t.priority === 4)
              ? 'none'
              : p.group_today;
          const today: GroupKey = { kind: 'day', date: local.today };
          const groups: TaskGroup[] =
            overdue.length > 0
              ? [{ key: { kind: 'overdue' }, adopt: [], tasks: overdue.map(wire) }]
              : [];
          const ctx = {
            lists: orderedLists(p.lists_sort).map((e) => e.list),
            today: local.today,
          };
          for (const group of groupTasks(tasks.map(wire), by, ctx, inDay)) {
            // Everything here is due today; the plain group is that day.
            groups.push({
              ...group,
              key: group.key.kind === 'plain' ? today : group.key,
              adopt: [today, ...group.adopt],
            });
          }
          const result: TodayView = {
            group_by: p.group_today,
            groups,
            done: done.map(wire),
            total: overdue.length + tasks.length + done.length,
          };
          return copy(result);
        }
        case 'todo_counts': {
          const local = a.local as LocalNow;
          checkClock(local);
          const dated = openDated();
          const overdue = dated.filter((t) => (t.due_date as string) < local.today).length;
          const today = dated.filter((t) => t.due_date === local.today);
          const later = dated
            .filter((t) => (t.due_date as string) > local.today)
            .sort(byDateThenDay);
          const counts: TodoCounts = {
            due_today: today.length,
            overdue,
            card: today.map(wire).sort(inDay).slice(0, 5),
            next: later[0] ? wire(later[0]) : null,
            any_tasks: all.length > 0,
          };
          return copy(counts);
        }
        case 'todo_upcoming': {
          const local = a.local as LocalNow;
          checkClock(local);
          const p = view();
          const dated = openDated().sort(byDateThenDay);
          const overdue = dated.filter((t) => (t.due_date as string) < local.today);
          const ctx = {
            lists: orderedLists(p.lists_sort).map((e) => e.list),
            today: local.today,
          };
          const groups: TaskGroup[] =
            overdue.length > 0
              ? [{ key: { kind: 'overdue' }, adopt: [], tasks: overdue.map(wire) }]
              : [];
          groups.push(
            ...groupTasks(
              dated.filter((t) => (t.due_date as string) >= local.today).map(wire),
              p.group_upcoming,
              ctx,
              byDateThenDay,
            ),
          );
          const result: UpcomingView = { group_by: p.group_upcoming, groups };
          return copy(result);
        }
        case 'todo_day_counts': {
          const from = a.from as string;
          const to = a.to as string;
          if (epochDay(from) === null || epochDay(to) === null) {
            throw fail('validation', 'Not a valid date');
          }
          if (from > to) throw fail('validation', 'The range ends before it starts');
          const counts = new Map<string, number>();
          for (const t of openDated()) {
            const day = t.due_date as string;
            if (day < from || day > to || t.id === a.exclude) continue;
            counts.set(day, (counts.get(day) ?? 0) + 1);
          }
          const out: DayCount[] = [...counts]
            .sort(([x], [y]) => (x < y ? -1 : 1))
            .map(([date, count]) => ({ date, count }));
          return copy(out);
        }
        case 'todo_lists': {
          const local = a.local as LocalNow;
          checkClock(local);
          const p = view();
          const dated = openDated();
          const overdue = dated.filter((t) => (t.due_date as string) < local.today).length;
          const dueToday = dated.filter((t) => t.due_date === local.today).length;
          const sidebar: SidebarView = {
            inbox_count: openIn(null).length,
            today_count: overdue + dueToday,
            overdue_count: overdue,
            lists: orderedLists(p.lists_sort),
            lists_sort: p.lists_sort,
          };
          return copy(sidebar);
        }
        case 'todo_list': {
          const local = a.local as LocalNow;
          checkClock(local);
          const list = findList(a.id);
          if (!list) throw listMissing();
          const p = view();
          const shown = openIn(list.id);
          const under = closedUnder(shown);
          const underIds = new Set(under.map((t) => t.id));
          const groups = groupTasks(
            [...shown, ...under].map(wire),
            list.group_by,
            { lists: [], today: local.today },
            compareTasks(list.task_sort),
          ).map((g) => ({
            ...g,
            // Adding inside a List group keeps the Task in this List.
            adopt: [{ kind: 'list', list_id: list.id } as GroupKey, ...g.adopt],
          }));
          nestGroups(groups);
          const closed = live()
            .filter(
              (t) =>
                !underIds.has(t.id) &&
                t.list_id === list.id &&
                (t.state === 'done' || t.state === 'wont') &&
                t.closed_at !== null,
            )
            .sort(
              (x, y) =>
                (y.closed_at as number) - (x.closed_at as number) ||
                (y.sort_key < x.sort_key ? -1 : y.sort_key > x.sort_key ? 1 : 0),
            )
            .map(wire);
          const mode: DoneInLists = p.done_in_lists;
          const start = (epochDay(local.today) as number) * DAY_MS - local.offset_min * 60_000;
          const doneToday = (t: Task) =>
            (t.closed_at as number) >= start && (t.closed_at as number) < start + DAY_MS;
          const done: ListDone =
            mode === 'hidden'
              ? { mode, shown: [], folded: [] }
              : mode === 'shown'
                ? { mode, shown: closed, folded: [] }
                : mode === 'folded'
                  ? { mode, shown: [], folded: closed }
                  : {
                      mode,
                      shown: closed.filter(doneToday),
                      folded: closed.filter((t) => !doneToday(t)),
                    };
          const result: ListView = { list: wireList(list), groups, done };
          return copy(result);
        }
        case 'todo_all': {
          const local = a.local as LocalNow;
          checkClock(local);
          const p = view();
          const ordered = orderedLists(p.lists_sort).map((e) => e.list);
          const tasks = [
            ...openIn(null),
            ...live().filter((t) => t.state === 'open' && t.list_id !== null),
          ];
          const result: AllView = {
            group_by: p.group_all,
            groups: nestGroups(
              groupTasks(
                [...tasks, ...closedUnder(tasks)].map(wire),
                p.group_all,
                { lists: ordered, today: local.today },
                compareTasks('manual'),
              ),
            ).filter((g) => g.tasks.length > 0),
          };
          return copy(result);
        }
        case 'todo_task_reorder': {
          const local = a.local as LocalNow;
          checkClock(local);
          const target = (a.target as GroupKey[] | undefined) ?? [];
          for (const key of target) {
            if (key.kind === 'day') {
              if (epochDay(key.date) === null) throw fail('validation', 'Not a valid date');
              if (key.date < local.today) throw fail('validation', 'That date is in the past');
            }
            if (key.kind === 'priority' && (key.priority < 1 || key.priority > 4)) {
              throw fail('validation', 'Priority is 1 to 4');
            }
          }
          const task = find(a.id);
          if (!task) throw missing();
          if (task.state !== 'open') throw fail('validation', 'That Task is already closed');
          const around = keysAround(all);
          const key = placeKey(
            neighbourKey(a.before, task.id, 'task'),
            neighbourKey(a.after, task.id, 'task'),
            around.before,
            around.following,
          );
          let keyChanged = false;
          let whenChanged = false;
          let priorityChanged = false;
          let listChanged = false;
          const missingList = (id: string | null) => id !== null && !findList(id);
          for (const k of target) {
            if (k.kind === 'day' && task.due_date !== k.date) {
              whenChanged =
                assignWhen(task, k.date, task.due_time, ruleOf(task), false) || whenChanged;
            } else if (k.kind === 'priority' && task.priority !== k.priority) {
              task.priority = k.priority;
              priorityChanged = true;
            } else if (k.kind === 'list' && task.list_id !== k.list_id) {
              if (missingList(k.list_id)) throw listMissing();
              if (hasLiveParent(task)) {
                throw fail('validation', 'A Sub-task stays in its parent’s List');
              }
              task.list_id = k.list_id;
              listChanged = true;
            }
          }
          if (key !== null && key !== task.sort_key) {
            task.sort_key = key;
            keyChanged = true;
          }
          if (keyChanged || whenChanged || priorityChanged || listChanged) {
            task.updated_at = Date.now();
            record(task, listChanged ? 'move' : 'update');
          }
          if (listChanged) {
            for (const d of below(task.id)) {
              d.list_id = task.list_id;
              d.updated_at = task.updated_at;
              record(d, 'move');
            }
          }
          return copy(wire(task));
        }
        case 'todo_list_reorder': {
          const list = findList(a.id);
          if (!list) throw listMissing();
          const around = keysAround(lists);
          const key = placeKey(
            neighbourKey(a.before, list.id, 'list'),
            neighbourKey(a.after, list.id, 'list'),
            around.before,
            around.following,
          );
          if (key !== null && key !== list.sort_key) {
            list.sort_key = key;
            list.updated_at = Date.now();
          }
          return copy(wireList(list));
        }
        case 'todo_list_set_sort': {
          const list = findList(a.id);
          if (!list) throw listMissing();
          const sort = a.sort as TaskSort;
          if (list.task_sort !== sort) {
            list.task_sort = sort;
            list.updated_at = Date.now();
          }
          return copy(wireList(list));
        }
        case 'todo_list_set_group': {
          const groupBy = a.groupBy as GroupBy;
          if (!['none', 'priority', 'due'].includes(groupBy)) {
            throw fail('validation', 'A List groups by Priority or Due date');
          }
          const list = findList(a.id);
          if (!list) throw listMissing();
          if (list.group_by !== groupBy) {
            list.group_by = groupBy;
            list.updated_at = Date.now();
          }
          return copy(wireList(list));
        }
        case 'todo_list_create': {
          const name = validateListName(a.name as string);
          if (nameTaken(name)) throw taken(name);
          const last = lists.reduce<string | null>(
            (max, l) => (max === null || l.sort_key > max ? l.sort_key : max),
            null,
          );
          const now = Date.now();
          const list: StoredList = {
            id: crypto.randomUUID(),
            name,
            emoji: null,
            sort_key: keyAfter(last),
            task_sort: 'manual',
            group_by: 'none',
            created_at: now,
            updated_at: now,
          };
          lists.push(list);
          return copy(wireList(list));
        }
        case 'todo_list_rename': {
          const name = validateListName(a.name as string);
          const list = findList(a.id);
          if (!list) throw listMissing();
          if (nameTaken(name, list.id)) throw taken(name);
          if (list.name !== name) {
            list.name = name;
            list.updated_at = Date.now();
          }
          return copy(wireList(list));
        }
        case 'todo_list_set_emoji': {
          const emoji = validateEmoji((a.emoji as string | null | undefined) ?? null);
          const list = findList(a.id);
          if (!list) throw listMissing();
          if (list.emoji !== emoji) {
            list.emoji = emoji;
            list.updated_at = Date.now();
          }
          return copy(wireList(list));
        }
        case 'todo_list_delete': {
          const list = findList(a.id);
          if (!list) throw listMissing();
          const choice = a.choice as DeleteChoice;
          let target: string | null = null;
          if (choice.kind === 'move_to_list') {
            if (choice.list_id === list.id) {
              throw fail('validation', 'Pick a different List to move them to');
            }
            if (!findList(choice.list_id)) throw listMissing();
            target = choice.list_id;
          }
          const now = Date.now();
          const deletion: ListDeletion = {
            list_id: list.id,
            deleted_task_ids: [],
            moved_task_ids: [],
          };
          for (const task of live().filter((t) => t.list_id === list.id)) {
            if (choice.kind === 'delete_tasks') {
              record(task, 'delete', { deletedAt: now });
              task.deleted = true;
              deletion.deleted_task_ids.push(task.id);
            } else {
              task.list_id = target;
              task.updated_at = now;
              record(task, 'move');
              deletion.moved_task_ids.push(task.id);
            }
          }
          list.deleted = true;
          list.updated_at = now;
          return copy(deletion);
        }
        case 'todo_list_restore': {
          const deletion = a.deletion as ListDeletion;
          const list = lists.find((l) => l.id === deletion.list_id);
          if (!list) throw listMissing();
          if (!list.deleted) throw fail('validation', "That List isn't deleted");
          if (nameTaken(list.name)) throw taken(list.name);
          const now = Date.now();
          list.deleted = false;
          list.updated_at = now;
          for (const id of deletion.deleted_task_ids) {
            const task = all.find((t) => t.id === id);
            if (task) {
              task.deleted = false;
              record(task, 'restore');
            }
          }
          for (const id of deletion.moved_task_ids) {
            const task = find(id);
            if (task) {
              task.list_id = list.id;
              task.updated_at = now;
              record(task, 'move');
            }
          }
          return copy(wireList(list));
        }
        case 'todo_search':
          return searchTasks(
            live().map(wire),
            comments.filter((c) => !c.deleted && find(c.task_id)).map(wireComment),
            a.query as string,
          );
        case 'todo_task': {
          const task = find(a.id);
          if (!task) throw missing();
          return copy(wire(task));
        }
        case 'todo_task_update': {
          const title = validateTitle(a.title as string);
          if ([...(a.notes as string)].length > 100_000) {
            throw fail('validation', 'Notes can be at most 100,000 characters');
          }
          const session = a.sessionId as string;
          if (!session.trim()) throw fail('validation', 'An editing session needs an id');
          const task = find(a.id);
          if (!task) throw missing();
          const notes = a.notes as string;
          if (task.title !== title || task.notes !== notes) {
            task.title = title;
            task.notes = notes;
            task.updated_at = Date.now();
            record(task, 'update', { session });
          }
          return copy(wire(task));
        }
        case 'todo_task_set_priority': {
          const priority = a.priority as number;
          if (!Number.isInteger(priority) || priority < 1 || priority > 4) {
            throw fail('validation', 'Priority is 1 to 4');
          }
          const task = find(a.id);
          if (!task) throw missing();
          if (task.state !== 'open') throw fail('validation', 'That Task is already closed');
          if (task.priority !== priority) {
            task.priority = priority;
            task.updated_at = Date.now();
            record(task, 'update');
          }
          return copy(wire(task));
        }
        case 'todo_task_wont_do': {
          const task = find(a.id);
          if (!task) throw missing();
          if (task.state !== 'open') throw fail('validation', 'That Task is already closed');
          if (ruleOf(task)) return skip(task.id, a.local as LocalNow);
          const now = freeStamp(task, Date.now(), 'closed_at');
          task.state = 'wont';
          task.closed_at = task.updated_at = now;
          record(task, 'tick');
          noteCascade(task, closeBelow(task, 'wont', now));
          return copy(wire(task));
        }
        case 'todo_task_delete': {
          const task = find(a.id);
          if (!task) throw missing();
          const now = freeStamp(task, Date.now(), 'deleted_at');
          // The whole tree goes with it, all stamped alike: Undo brings back exactly these.
          for (const t of [task, ...below(task.id)]) {
            t.deleted = true;
            t.deleted_at = now;
            t.updated_at = now;
            record(t, 'delete', { deletedAt: now });
          }
          return null;
        }
        case 'todo_task_restore': {
          const task = all.find((t) => t.id === a.id);
          if (!task) throw missing();
          if (!task.deleted) throw fail('validation', "That Task isn't deleted");
          const stamp = task.deleted_at;
          task.deleted = false;
          task.updated_at = Date.now();
          if (task.list_id !== null && !findList(task.list_id)) task.list_id = null;
          record(task, 'restore');
          // The Sub-tasks deleted with it (the same stamp) come back in its List.
          if (stamp !== undefined) {
            for (const d of below(task.id, all)) {
              if (!d.deleted || d.deleted_at !== stamp) continue;
              d.deleted = false;
              d.list_id = task.list_id;
              d.updated_at = task.updated_at;
              record(d, 'restore');
            }
          }
          return copy(wire(task));
        }
        case 'activity_item': {
          // A Task's History: its lines and its Comments' rows (the mock's zone is UTC).
          const item = a.item as { module: string; entity: string; id: string };
          const task = all.find((t) => t.id === item.id);
          if (item.module !== 'todo' || item.entity !== 'task' || !task) {
            return { days: [], next: null, top: null };
          }
          return taskTimeline(
            logs.get(task.id) ?? [],
            commentLog.filter((e) => e.taskId === task.id),
            listLabel,
            (id) => all.find((t) => t.id === id)?.title ?? 'a deleted Task',
            {
              item: { module: 'todo', entity: 'task', id: task.id },
              title: task.title,
              status: task.deleted
                ? 'deleted'
                : task.state === 'done'
                  ? 'done'
                  : task.state === 'wont'
                    ? 'wont'
                    : 'open',
              due: task.due_date,
            },
            (a.cursor as string | null) ?? null,
            Math.min(Math.max(Number(a.limit ?? 50), 1), 200),
            { id: 'mock-me', name: 'Alex’s MacBook Pro' },
            // Mirrors `subtask_rows`: each Sub-task's creation, seen from its parent.
            all.flatMap((t) => {
              const made = (logs.get(t.id) ?? []).find((r) => r.op === 'create');
              return made && made.snapshot.parent_id === task.id && t.repeat_of === null
                ? [{ at: made.at, seq: made.seq, title: t.title }]
                : [];
            }),
          );
        }
        case 'todo_comments': {
          if (!find(a.taskId)) throw missing();
          const own = comments
            .filter((c) => c.task_id === a.taskId && !c.deleted)
            // Ties keep the order they were added in, like Rust's time-ordered ids.
            .sort((x, y) => x.created_at - y.created_at);
          return copy(own.map(wireComment));
        }
        case 'todo_comment_add': {
          const body =
            a.allowBlank === true ? (a.body as string).trim() : validateBody(a.body as string);
          if (!find(a.taskId)) throw missing();
          const now = Date.now();
          const comment: StoredComment = {
            id: crypto.randomUUID(),
            task_id: a.taskId as string,
            body,
            edited: false,
            created_at: now,
            updated_at: now,
          };
          comments.push(comment);
          noteComment(comment, 'commented', now);
          return copy(wireComment(comment));
        }
        case 'todo_comment_edit': {
          const body =
            a.allowBlank === true ? (a.body as string).trim() : validateBody(a.body as string);
          const comment = findComment(a.id);
          if (!comment) throw commentMissing();
          if (comment.body !== body) {
            comment.body = body;
            comment.updated_at = Math.max(Date.now(), comment.created_at + 1);
            comment.edited = true;
            noteComment(comment, 'comment_edited', comment.updated_at);
          }
          return copy(wireComment(comment));
        }
        case 'todo_comment_delete': {
          const comment = findComment(a.id);
          if (!comment) throw commentMissing();
          comment.deleted = true;
          noteComment(comment, 'comment_deleted');
          return null;
        }
        case 'todo_comment_restore': {
          const comment = comments.find((c) => c.id === a.id);
          if (!comment) throw commentMissing();
          if (!comment.deleted) throw fail('validation', "That comment isn't deleted");
          comment.deleted = false;
          noteComment(comment, 'restored');
          return copy(wireComment(comment));
        }
        default:
          return undefined;
      }
    },
  };
}
