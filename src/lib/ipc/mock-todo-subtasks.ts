/**
 * The Sub-task rules of the browser mock (ADR 0029): cascade close, reopen, roll, skip, delete
 * and restore of a tree. Mirrors crates/todo (tree.rs and the Sub-task parts of tick.rs); the
 * shared cases are in fixtures/subtasks.json. The Task store and its change log belong to
 * `createTodoMock`, which passes them in.
 */

import type { Task } from './bindings';
import { occurrenceId } from './mock-occurrence';
import type { LogRecord } from './mock-todo-activity';
import { nestTasks } from './mock-todo-tree';

/** A Task as the mock stores it: `deleted` marks a soft delete, which Undo clears. */
export type Stored = Task & { deleted?: boolean; deleted_at?: number };

/** What the rules need of the mock's store. */
export interface SubtaskStore {
  /** Every Task, deleted ones too. */
  all: Stored[];
  live: () => Stored[];
  find: (id: unknown) => Stored | undefined;
  logs: Map<string, LogRecord[]>;
  record: (
    t: Stored,
    op: LogRecord['op'],
    opts?: { session?: string; deletedAt?: number; skipped?: boolean },
  ) => void;
  /** Sibling order: the sort key, then the id. */
  byKey: (a: Task, b: Task) => number;
}

export function createSubtaskRules({ all, live, find, logs, record, byKey }: SubtaskStore) {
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
  const reopenPlain = (task: Stored, cascade: boolean): void => {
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
  };

  /** Whether putting `task` under `parent` would make it its own ancestor (or parent itself). */
  const wouldCycle = (task: Stored, parent: Stored): boolean =>
    parent.id === task.id || below(task.id).some((d) => d.id === parent.id);

  return {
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
