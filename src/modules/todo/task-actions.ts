import { lightTick } from '../../lib/haptic';
import type { Completion, DueChange, GroupKey, Task, TodoList } from '../../lib/ipc/bindings';
import { IpcError } from '../../lib/ipc/unwrap';
import { notify, notifyAction, notifyError, notifyUndo } from '../../lib/ui/toast';
import type { WhenValue } from '../../lib/ui/WhenPicker.svelte';
import type { RepeatRule } from '../../lib/ui/when-repeat';
import { viewport } from '../../lib/viewport.svelte';
import { todoClock } from './clock.svelte';
import {
  completedRepeatMessage,
  dateUpdatedMessage,
  rescheduledMessage,
  rescheduledToMessage,
  skippedMessage,
  taskRepeat,
  whenLook,
} from './dates';
import { deletePrompt } from './delete-prompt.svelte';
import type { Neighbours } from './drag-math';
import { movedMessage } from './lists';
import { todoNav } from './nav.svelte';
import { openSteps, tickAllSteps } from './notes';
import {
  completeTask,
  deleteTask,
  fetchTask,
  invalidateTodo,
  moveOverdue,
  moveTask,
  removeCachedTask,
  reopenCascade,
  reopenTask,
  reorderTask,
  reparentTask,
  restoreTask,
  restoreWhen,
  setCollapsed,
  setPriority,
  setWhen,
  skipTask,
  treeCounts,
  updateTask,
  wontDo,
} from './queries';
import { smartDay } from './smart-day';
import { stepsPrompt } from './steps-prompt.svelte';
import { taskSheet } from './task-sheet.svelte';
import {
  cascadeMessage,
  completedMessage,
  deletedMessage,
  reopenedTooMessage,
  wontMessage,
} from './tasks';
import { listView, smartView, type TodoView } from './views';

/**
 * Ticks a Task. One with unticked Checklist items asks first, every time (the Dialog offers
 * Cancel, "Tick all and complete" and Complete); any other completes at once, see `completeNow`.
 */
export async function tickTask(task: Task): Promise<void> {
  if (task.state === 'open' && openSteps(task.notes) > 0) {
    stepsPrompt.ask(task);
    return;
  }
  await completeNow(task);
}

/**
 * "Tick all and complete": the notes get every step ticked, then the Task is completed. Undo
 * reopens it and puts the original notes back (a repeating Task's rewind already restores them).
 */
export async function tickAllAndComplete(task: Task): Promise<void> {
  const notes = tickAllSteps(task.notes);
  try {
    await updateTask(task.id, task.title, notes, crypto.randomUUID());
  } catch (e) {
    notifyError(e instanceof IpcError ? e.message : "Couldn't tick the steps");
    return;
  }
  await completeNow({ ...task, notes }, task.notes);
}

/**
 * Completes a Task without asking: it leaves the page at once, then "Completed “…”" offers Undo,
 * which reopens it in its old place. A repeating Task stays: the toast says where it went
 * ("· next Sat 24 Oct") and Undo reopens that occurrence, which rewinds the Task. A failed write
 * brings the Task back from Rust's truth. Returns the Task as it is now, or none on failure.
 * `undoNotes` are the notes to put back on Undo, when completing changed them (Tick all).
 */
export async function completeNow(task: Task, undoNotes?: string): Promise<Task | null> {
  // A light tick on a phone, at once, while the touch that asked for it still counts. It fires on
  // every completion there, whatever started it (a v1 decision).
  if (viewport.isPhone) lightTick();
  const repeating = task.repeat_freq !== null;
  if (!repeating) removeCachedTask(task.id);
  let done: Completion;
  try {
    done = await completeTask(task.id);
  } catch {
    void invalidateTodo();
    notifyError("Couldn't complete the Task");
    return null;
  }
  void invalidateTodo();
  const next = done.occurrence && done.task.due_date;
  // A parent takes its open Sub-tasks with it: the toast says how many, and Undo brings them back.
  const cascaded = done.occurrence ? 0 : done.cascaded;
  const message = next
    ? completedRepeatMessage(task.title, next, todoClock.today)
    : cascaded > 0
      ? cascadeMessage('Completed', task.title, cascaded)
      : completedMessage(task.title);
  notifyUndo(
    message,
    () => {
      (cascaded > 0
        ? reopenCascade(task.id, true)
        : reopenTask(done.occurrence?.id ?? task.id, true)
      )
        .then((reopened) =>
          // A repeating Task's rewind has put its notes back; a plain one needs them restored.
          undoNotes !== undefined && !done.occurrence && reopened.notes !== undoNotes
            ? updateTask(reopened.id, reopened.title, undoNotes, crypto.randomUUID(), true).catch(
                () => notifyError("Couldn't put the notes back"),
              )
            : undefined,
        )
        .catch(() => notifyError("Couldn't reopen the Task"))
        .finally(() => void invalidateTodo());
    },
    cascaded > 0 ? {} : tasksGroup('complete', (n) => `${n} Tasks completed`),
  );
  return done.task;
}

/** Undo toasts of one kind merge: a burst of ticks is one "3 Tasks completed". */
const tasksGroup = (group: string, many: (n: number) => string) => ({ group, many });

/** Moves a Task to a List (null is the Inbox); Undo puts it back where it was. */
export async function moveTaskTo(task: Task, to: TodoList | null): Promise<void> {
  const from = task.list_id;
  if ((to?.id ?? null) === from) return;
  try {
    await moveTask(task.id, to?.id ?? null);
  } catch {
    notifyError("Couldn't move the Task");
    return;
  } finally {
    void invalidateTodo();
  }
  notifyUndo(
    movedMessage(to),
    () => {
      moveTask(task.id, from, true)
        .catch(() => notifyError("Couldn't move the Task back"))
        .finally(() => void invalidateTodo());
    },
    {
      group: 'move-list',
      where: to ? `“${to.name}”` : 'the Inbox',
      many: (n, where) => `${n} Tasks moved${where ? ` to ${where}` : ''}`,
    },
  );
}

/**
 * Brings a done Task back to open, in its old place and on its old date. An occurrence of a
 * repeating Task rewinds the Task, if it is the latest; an older one says why it cannot.
 */
export async function untickTask(task: Task): Promise<void> {
  // Bringing a Sub-task back brings its closed parents back: read them before the call, so the
  // toast can name them.
  const closed = await closedAncestors(task);
  try {
    await reopenTask(task.id);
  } catch (e) {
    notifyError(e instanceof IpcError ? e.message : "Couldn't reopen the Task");
    return;
  } finally {
    void invalidateTodo();
  }
  if (closed.length > 0) notify(reopenedTooMessage(closed));
}

/** The titles of the closed Tasks above a Sub-task, nearest first (those unticking it reopens). */
async function closedAncestors(task: Task): Promise<string[]> {
  if (task.parent_id === null || task.repeat_of !== null) return [];
  const titles: string[] = [];
  const seen = new Set([task.id]);
  try {
    for (let id: string | null = task.parent_id; id !== null && !seen.has(id); ) {
      seen.add(id);
      const parent = await fetchTask(id);
      if (parent.state !== 'open') titles.push(parent.title);
      id = parent.parent_id;
    }
  } catch {
    // A parent that is gone is no parent: say nothing about it.
  }
  return titles;
}

/** Puts dates back as they were: Undo for a date change. */
function undoWhen(changes: DueChange[], failure: string): void {
  restoreWhen(changes)
    .catch(() => notifyError(failure))
    .finally(() => void invalidateTodo());
}

/**
 * Gives a Task a new date, time and Repeat, or none. On the desktop "Date updated to Tomorrow"
 * (or "Date removed") offers Undo, which puts the old date, time and Repeat back even when the date
 * is in the past; a burst of changes merges into one toast. The phone shows no toast. Rust refuses
 * a past date; the reason shows. `repeat` is the Repeat after the change: pass `taskRepeat(task)`
 * to keep it.
 */
export async function setTaskWhen(
  task: Task,
  date: string | null,
  time: string | null,
  repeat: RepeatRule | null,
): Promise<void> {
  let after: Task;
  try {
    after = await setWhen(task.id, date, time, repeat);
  } catch (e) {
    notifyError(e instanceof IpcError ? e.message : "Couldn't change the date");
    return;
  } finally {
    void invalidateTodo();
  }
  announceWhenChange(task, after);
}

/**
 * The desktop "Date updated to …" toast with Undo, when `after` has a different date, time or
 * Repeat than `task` had. Everything that changes a date (the When picker, Quick edit, a drop on a
 * day) says it through here. The phone shows nothing.
 */
export function announceWhenChange(task: Task, after: Task): void {
  const before: DueChange = {
    id: task.id,
    due_date: task.due_date,
    due_time: task.due_time,
    repeat: taskRepeat(task),
  };
  const now = taskRepeat(after);
  if (
    after.due_date === before.due_date &&
    after.due_time === before.due_time &&
    JSON.stringify(now) === JSON.stringify(before.repeat)
  ) {
    return;
  }
  if (viewport.isPhone) return;
  const label =
    after.due_date === null ? undefined : whenLook(after.due_date, todoClock.today).label;
  notifyUndo(
    // The date is underlined: "Date updated to Tomorrow".
    after.due_date === null
      ? dateUpdatedMessage(null, todoClock.today)
      : ['Date updated to ', { link: whenLook(after.due_date, todoClock.today).label }],
    () => undoWhen([before], "Couldn't undo the date change"),
    {
      ...tasksGroup('when', (n) => `${n} dates updated`),
      many: (n, where) => (where ? `${n} dates updated to ${where}` : `${n} dates updated`),
      where: label,
      subject: task.id,
    },
  );
}

/**
 * The desktop toast after a Task is added: "Task added to <List>" with Open, which opens the new
 * Task's modal (`open` says how, when the page may not be Todo's). Sub-tasks, the list and day
 * composers, Quick add and the palette all use it.
 */
export function announceTaskAdded(
  task: Pick<Task, 'id' | 'list_id'>,
  where: string,
  open: (id: string) => void = (id) => taskSheet.open(id),
  openList: (view: TodoView) => void = (view) => taskSheet.leaveFor(() => todoNav.go(view)),
): void {
  const view = task.list_id === null ? smartView('inbox') : listView(task.list_id);
  notifyAction(['Task added to ', { link: where, onClick: () => openList(view) }], 'Open', () =>
    open(task.id),
  );
}

/** The ☀ on a row: due today, keeping its time and its Repeat. */
export const dateTaskToday = (task: Task): Promise<void> =>
  setTaskWhen(task, todoClock.today, task.due_time, taskRepeat(task));

/** The row's quick-day button and T: Tomorrow for a Task due today, else Today; the time and Repeat stay. */
export const dateTaskSmart = (task: Task): Promise<void> =>
  setTaskWhen(task, smartDay(task.due_date, todoClock.today).date, task.due_time, taskRepeat(task));

/**
 * "Skip to ‹date›": a repeating Task moves to its next date and records no occurrence. Undo moves
 * it back. `run` is the command that does it: Skip itself, or Won't do (which Rust turns into a
 * Skip for a repeating Task).
 */
export async function skipRepeating(
  task: Task,
  run: (id: string) => Promise<Task> = skipTask,
): Promise<void> {
  const before: DueChange = {
    id: task.id,
    due_date: task.due_date,
    due_time: task.due_time,
    repeat: taskRepeat(task),
  };
  let after: Task;
  try {
    after = await run(task.id);
  } catch (e) {
    notifyError(e instanceof IpcError ? e.message : "Couldn't skip the Task");
    return;
  } finally {
    void invalidateTodo();
  }
  if (after.due_date === null) return;
  notifyUndo(
    skippedMessage(task.title, after.due_date, todoClock.today),
    () => undoWhen([before], "Couldn't undo the skip"),
    tasksGroup('skip', (n) => `${n} repeats skipped`),
  );
}

/**
 * Reschedule: moves every Overdue Task to the picked When (no date clears them), then says where.
 * On the desktop the toast is "3 tasks rescheduled to Today" with Undo, which puts each of
 * `overdue` (the Tasks as the page shows them) back; the phone's toast is plain, with no Undo.
 */
export async function rescheduleOverdue(when: WhenValue, overdue: Task[] = []): Promise<void> {
  const before: DueChange[] = overdue.map((t) => ({
    id: t.id,
    due_date: t.due_date,
    due_time: t.due_time,
    repeat: taskRepeat(t),
  }));
  let done: Awaited<ReturnType<typeof moveOverdue>>;
  try {
    done = await moveOverdue(when.date, when.time, when.repeat ?? null);
  } catch (e) {
    notifyError(e instanceof IpcError ? e.message : "Couldn't reschedule the Tasks");
    return;
  } finally {
    void invalidateTodo();
  }
  // Nothing was Overdue any more: nothing to say. The day is Rust's, as a time alone is dated there.
  if (done.moved === 0) return;
  if (viewport.isPhone) notify(rescheduledMessage(done.date));
  else {
    notifyUndo(rescheduledToMessage(done.moved, done.date, todoClock.today), () =>
      undoWhen(before, "Couldn't undo the reschedule"),
    );
  }
}

/**
 * Sets a Task's Priority (1 to 4). "“Pay rent” → P1" offers Undo; changing it again replaces the
 * toast instead of stacking them.
 */
export async function setTaskPriority(task: Task, priority: number): Promise<void> {
  if (task.priority === priority) return;
  try {
    await setPriority(task.id, priority);
  } catch (e) {
    notifyError(e instanceof IpcError ? e.message : "Couldn't change the Priority");
    return;
  } finally {
    void invalidateTodo();
  }
}

/**
 * Won't do: the Task joins Done with a ⊗ and Undo reopens it. Rust owns the rule: on a repeating
 * Task the same command is a Skip (the next date, no occurrence recorded), so the toast and its
 * Undo follow `repeat_freq` only to say and undo what happened.
 */
export async function wontDoTask(task: Task): Promise<void> {
  if (task.state !== 'open') return;
  if (task.repeat_freq !== null) {
    await skipRepeating(task, wontDo);
    return;
  }
  // A parent takes its open Sub-tasks with it; the count is read first, as Won't do returns the Task.
  const taken = task.child_total > 0 ? await openBelow(task.id) : 0;
  removeCachedTask(task.id);
  try {
    await wontDo(task.id);
  } catch (e) {
    void invalidateTodo();
    notifyError(e instanceof IpcError ? e.message : "Couldn't mark the Task Won't do");
    return;
  }
  void invalidateTodo();
  notifyUndo(
    taken > 0 ? cascadeMessage('Won’t do', task.title, taken) : wontMessage(task.title),
    () => {
      (taken > 0 ? reopenCascade(task.id, true) : reopenTask(task.id, true))
        .catch(() => notifyError("Couldn't reopen the Task"))
        .finally(() => void invalidateTodo());
    },
    taken > 0 ? {} : tasksGroup('wont', (n) => `${n} Tasks marked Won’t do`),
  );
}

/** How many open Sub-tasks a Task has below it; none when that cannot be read. */
async function openBelow(id: string): Promise<number> {
  try {
    return (await treeCounts(id)).open;
  } catch {
    return 0;
  }
}

/** Deletes a Task at once; the toast names it and Undo brings it back. Resolves true on success. */
export async function deleteTaskWithUndo(task: Task): Promise<boolean> {
  // Its Sub-tasks go with it: ask first, naming how many.
  let subtasks = 0;
  if (task.child_total > 0) {
    try {
      subtasks = (await treeCounts(task.id)).descendants;
    } catch {
      subtasks = task.child_total;
    }
    if (subtasks > 0 && !(await deletePrompt.ask(task, subtasks))) return false;
  }
  removeCachedTask(task.id);
  try {
    await deleteTask(task.id);
  } catch {
    void invalidateTodo();
    notifyError("Couldn't delete the Task");
    return false;
  }
  void invalidateTodo();
  notifyUndo(
    deletedMessage(task.title, subtasks),
    () => {
      restoreTask(task.id, true)
        .catch((e) => notifyError(e instanceof IpcError ? e.message : "Couldn't restore the Task"))
        .finally(() => void invalidateTodo());
    },
    subtasks > 0 ? {} : tasksGroup('delete', (n) => `${n} Tasks deleted`),
  );
  return true;
}

/** Where a dragged Task lands: between two neighbours, in the group that adopts `adopt`. */
export interface Placement extends Neighbours {
  /** What the group adopts (see `TaskGroup.adopt`): a day, a Priority or a List. */
  adopt: GroupKey[];
}

/**
 * Puts a Task in a place of the shared manual order, and in the group it was dropped into: that
 * group's day, Priority or List becomes the Task's. Says nothing on success.
 */
export async function placeTask(task: Task, to: Placement): Promise<void> {
  let after: Task;
  try {
    after = await reorderTask(task.id, to.before, to.after, to.adopt);
  } catch (e) {
    notifyError(e instanceof IpcError ? e.message : "Couldn't move the Task");
    return;
  } finally {
    void invalidateTodo();
  }
  // Dropped in another day's group: the date changed, so it says so (and offers Undo) like any date change.
  announceWhenChange(task, after);
}

/** Folds a Task's Sub-tasks away, or shows them again (synced). */
export async function toggleCollapsed(task: Task): Promise<void> {
  try {
    await setCollapsed(task.id, !task.collapsed);
  } catch {
    notifyError("Couldn't fold the Sub-tasks");
  } finally {
    void invalidateTodo();
  }
}

/** Where a dragged Task lands as a Sub-task: under a parent (none is top level) between two siblings. */
export interface Reparenting extends Neighbours {
  parent: string | null;
}

/**
 * Drag-indent: puts a Task (and its Sub-tasks with it) under a parent, between two siblings, in one
 * change. Says nothing on success; a refused move (a cycle) says why.
 */
export async function reparentTo(task: Task, to: Reparenting): Promise<void> {
  try {
    await reparentTask(task.id, to.parent, to.before, to.after);
  } catch (e) {
    notifyError(e instanceof IpcError ? e.message : "Couldn't move the Task");
  } finally {
    void invalidateTodo();
  }
}

/** Dropping a Task on a bar segment or a List in the Lists menu: a List (or the Inbox) moves it there, Today dates it today. All with Undo. */
export async function dropTaskOnTarget(
  task: Task,
  target: { kind: 'inbox' } | { kind: 'today' } | { kind: 'list'; list: TodoList },
): Promise<void> {
  if (target.kind === 'today') await dateTaskToday(task);
  else await moveTaskTo(task, target.kind === 'inbox' ? null : target.list);
}
