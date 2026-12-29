import { commands, type StagedFile } from '../../lib/ipc/bindings';
import { IpcError, unwrap } from '../../lib/ipc/unwrap';
import type { CommentTaskStanding, JournalCommentsContribution } from '../../lib/router';
import { todoClock } from './clock.svelte';
import { addCommentFromJournal } from './comment-actions';
import { openTasksOf, pickerRows } from './comment-picker';
import { todoKeys } from './queries';

/**
 * Todo's Comments for the Journal's days. Under the Todo key, so every Todo change (this device's,
 * the Todo widget's, a sync) reloads them with the rest of Todo.
 */
export const journalComments: JournalCommentsContribution = {
  key: (first, last) => [...todoKeys.all, 'comments-on-days', first, last],
  load: (first, last, timeZone) => unwrap(commands.todoCommentsBetween(first, last, timeZone)),
  openTask: (taskId) => `/todo?task=${taskId}`,
  openTasks: async () => openTasksOf(await unwrap(commands.todoAll(todoClock.local()))),
  pickerRows,
  post: (taskId, body, files: StagedFile[]) => addCommentFromJournal(taskId, body, files),
  standing: taskStanding,
};

/** A Task as a kept Comment finds it: deleted (its Comment waits for another Task), done or open. */
export async function taskStanding(taskId: string): Promise<CommentTaskStanding> {
  try {
    const task = await unwrap(commands.todoTask(taskId));
    return { state: task.state === 'open' ? 'open' : 'done', title: task.title };
  } catch (e) {
    if (e instanceof IpcError && e.code === 'not_found') return { state: 'gone', title: '' };
    throw e;
  }
}
