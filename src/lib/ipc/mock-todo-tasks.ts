/** The Todo mock's tasks commands. */

import type { RepeatRule } from '../ui/when-repeat';
import type {
  GroupKey,
  LocalNow,
  NewTaskDetails,
  NewWhen,
  ParseRequest,
  QuickEdit,
  Task,
  TreeCounts,
} from './bindings';
import { keyAfter, placeKey } from './mock-todo-order';
import { parseText } from './mock-todo-parse';
import {
  assignWhen,
  byKey,
  checkClock,
  checkRule,
  copy,
  epochDay,
  fail,
  foldName,
  isTime,
  ruleOf,
  settleWhen,
  validateTitle,
  validateUnderstood,
} from './mock-todo-rules';
import type { Args, Handlers, TodoState } from './mock-todo-state';

export function tasksHandlers(s: TodoState): Handlers {
  const {
    all,
    below,
    find,
    findList,
    freeStamp,
    hasLiveParent,
    keysAround,
    listMissing,
    live,
    liveLists,
    missing,
    neighbourKey,
    record,
    wire,
    wouldCycle,
  } = s;
  const quickEdit = (a: Args, restoring: boolean) => {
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
  };
  return {
    todo_task_create: (a) => {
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
    },
    todo_task_tree_counts: (a) => {
      if (!find(a.id)) throw missing();
      const sub = below(a.id as string);
      const counts: TreeCounts = {
        descendants: sub.length,
        open: sub.filter((t) => t.state === 'open').length,
      };
      return copy(counts);
    },
    todo_task_children: (a) => {
      if (!find(a.id)) throw missing();
      return copy(
        live()
          .filter((t) => t.parent_id === a.id)
          .sort(byKey)
          .map(wire),
      );
    },
    todo_task_set_collapsed: (a) => {
      const task = find(a.id);
      if (!task) throw missing();
      if (task.collapsed !== a.collapsed) {
        task.collapsed = a.collapsed as boolean;
        task.updated_at = Date.now();
        record(task, 'update');
      }
      return copy(wire(task));
    },
    todo_task_reparent: (a) => {
      const task = find(a.id);
      if (!task) throw missing();
      const parentId = (a.parentId as string | null | undefined) ?? null;
      const parent = parentId === null ? null : (find(parentId) ?? null);
      if (parentId !== null && !parent) throw missing();
      if (parent && wouldCycle(task, parent)) {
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
    },
    todo_task_move: (a) => {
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
    },
    todo_parse: (a) => {
      const request = a.request as ParseRequest;
      const refs = liveLists().map((l) => ({ id: l.id, name: l.name }));
      return copy(parseText(request, refs, foldName));
    },
    todo_task_reorder: (a) => {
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
          whenChanged = assignWhen(task, k.date, task.due_time, ruleOf(task), false) || whenChanged;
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
    },
    todo_task: (a) => {
      const task = find(a.id);
      if (!task) throw missing();
      return copy(wire(task));
    },
    todo_task_update: (a) => {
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
    },
    todo_task_set_priority: (a) => {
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
    },
    todo_task_delete: (a) => {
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
    },
    todo_task_restore: (a) => {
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
    },
    todo_task_quick_edit: (a) => quickEdit(a, false),
    todo_task_quick_edit_undo: (a) => quickEdit(a, true),
  };
}
