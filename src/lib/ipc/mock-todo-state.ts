/**
 * What every Todo mock command works on: the stored Tasks, Lists and Comments, the change log, and
 * the small helpers that read and write them. The commands are in `mock-todo-*.ts` by area.
 */

import type { TimeFormat } from '../time/format';
import { nextDue, type RepeatRule } from '../ui/when-repeat';
import type { Comment, LocalNow, Task, TodoList } from './bindings';
import type { CommentEvent, LogRecord } from './mock-todo-activity';
import { readPrefs, sortLists, type ViewPrefs } from './mock-todo-arrange';
import {
  assignWhen,
  byKey,
  byListKey,
  checkClock,
  copy,
  fail,
  foldName,
  ruleOf,
} from './mock-todo-rules';
import { createSubtaskRules, type Stored } from './mock-todo-subtasks';

export type StoredList = TodoList & { deleted?: boolean; deleted_at?: number };
export type StoredComment = Comment & { deleted?: boolean; deleted_at?: number };

/** A command's arguments, as the IPC mock passes them. */
export type Args = Record<string, unknown>;

/** The mock's commands of one area, by name. */
export type Handlers = Record<string, (a: Args) => unknown>;

/** Runs any command of the mock (a command that is another command's Undo calls it). */
export type Call = (cmd: string, a: Args) => unknown;

export function createTodoState(prefs: (key: string) => unknown = () => undefined) {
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
  const {
    below,
    hasLiveParent,
    closedUnder,
    nestGroups,
    freeStamp,
    noteCascade,
    closeBelow,
    resetBelow,
    rollBelow,
    unrollBelow,
    unresetBelow,
    reopenPlain,
    wouldCycle,
  } = createSubtaskRules({ all, live, find, logs, record, byKey });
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
  /** The `core.time_format` Preference, 12-hour until 24-hour is chosen. */
  const timeFormat = (): TimeFormat => (prefs('core.time_format') === '24h' ? '24h' : '12h');
  return {
    timeFormat,
    all,
    lists,
    comments,
    logs,
    commentLog,
    noteComment,
    ops,
    held,
    waiting,
    HELD_FIELDS,
    record,
    listLabel,
    findComment,
    commentMissing,
    wireComment,
    countComments,
    live,
    find,
    missing,
    listMissing,
    liveLists,
    findList,
    nameTaken,
    taken,
    openIn,
    openDated,
    view,
    orderedLists,
    neighbourKey,
    keysAround,
    applyWhen,
    wire,
    skip,
    wireList,
    below,
    hasLiveParent,
    closedUnder,
    nestGroups,
    freeStamp,
    noteCascade,
    closeBelow,
    resetBelow,
    rollBelow,
    unrollBelow,
    unresetBelow,
    reopenPlain,
    wouldCycle,
  };
}

export type TodoState = ReturnType<typeof createTodoState>;
