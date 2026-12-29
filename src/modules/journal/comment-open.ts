import type { JournalCommentsContribution, RoutePath } from '../../lib/router';

/**
 * Opens the Task a Comment is on, through the Module that offers Comments. False, and nothing
 * happens, when no Module is on to offer them.
 */
export function openComment(
  navigate: (path: RoutePath) => void,
  comments: JournalCommentsContribution | null,
  taskId: string,
): boolean {
  if (!comments) return false;
  navigate(comments.openTask(taskId));
  return true;
}
