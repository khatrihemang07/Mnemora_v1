import { commands } from '../../lib/ipc/bindings';
import { unwrap } from '../../lib/ipc/unwrap';
import type { JournalCommentsContribution } from '../../lib/router';
import { todoKeys } from './queries';

/**
 * Todo's Comments for the Journal's days. Under the Todo key, so every Todo change (this device's,
 * the Todo widget's, a sync) reloads them with the rest of Todo.
 */
export const journalComments: JournalCommentsContribution = {
  key: (first, last) => [...todoKeys.all, 'comments-on-days', first, last],
  load: (first, last, timeZone) => unwrap(commands.todoCommentsBetween(first, last, timeZone)),
  openTask: (taskId) => `/todo?task=${taskId}`,
};
