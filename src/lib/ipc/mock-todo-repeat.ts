/** The Todo mock's repeat commands. */

import { nextDue, type RepeatRule } from '../ui/when-repeat';
import type { Completion, DueChange, LocalNow, Rescheduled, Task } from './bindings';
import { occurrenceId } from './mock-occurrence';
import {
  checkClock,
  checkRule,
  copy,
  epochDay,
  fail,
  isTime,
  resetChecklist,
  ruleOf,
  settleWhen,
} from './mock-todo-rules';
import type { Call, Handlers, TodoState } from './mock-todo-state';
import type { Stored } from './mock-todo-subtasks';

export function repeatHandlers(s: TodoState, call: Call): Handlers {
  const {
    all,
    applyWhen,
    closeBelow,
    comments,
    find,
    freeStamp,
    live,
    missing,
    noteCascade,
    openDated,
    record,
    reopenPlain,
    rollBelow,
    skip,
    unresetBelow,
    unrollBelow,
    wire,
  } = s;
  return {
    todo_task_complete: (a) => {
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
        for (const c of comments.filter((c) => c.task_id === task.id)) c.task_id = occurrence.id;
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
    },
    todo_task_skip: (a) => {
      return skip(a.id as string, a.local as LocalNow);
    },
    todo_task_reopen: (a) => {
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
      reopenPlain(task, false);
      return copy(wire(task));
    },
    todo_task_reopen_cascade: (a) => {
      const task = find(a.id);
      if (!task) throw missing();
      if (task.state === 'open') throw fail('validation', 'That Task is already open');
      // A repeating Task's occurrence is rewound (reopen); only a plain Task takes its Sub-tasks back.
      if (task.repeat_of !== null) return call('todo_task_reopen', a);
      reopenPlain(task, true);
      return copy(wire(task));
    },
    todo_task_set_when: (a) => {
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
    },
    todo_tasks_restore_when: (a) => {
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
    },
    todo_tasks_move_overdue: (a) => {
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
    },
    todo_task_wont_do: (a) => {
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
    },
  };
}
