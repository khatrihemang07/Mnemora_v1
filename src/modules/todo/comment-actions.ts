import type { Comment } from '../../lib/ipc/bindings';
import { IpcError } from '../../lib/ipc/unwrap';
import { notifyError, notifyUndo } from '../../lib/ui/toast';
import { addComment, deleteComment, editComment, invalidateTodo, restoreComment } from './queries';

const reason = (e: unknown, fallback: string) => (e instanceof IpcError ? e.message : fallback);

/** Adds a Comment; false (with the reason shown) when it could not be saved, so the text stays. */
export async function postComment(taskId: string, body: string): Promise<boolean> {
  try {
    await addComment(taskId, body);
    return true;
  } catch (e) {
    notifyError(reason(e, "Couldn't add the comment"));
    return false;
  } finally {
    void invalidateTodo();
  }
}

/** Saves an edited Comment (an unchanged or blank one is the caller's to skip); false (with the reason shown) when it could not be saved, so the text stays. */
export async function saveCommentEdit(id: string, body: string): Promise<boolean> {
  try {
    await editComment(id, body);
    return true;
  } catch (e) {
    notifyError(reason(e, "Couldn't save the comment"));
    return false;
  } finally {
    void invalidateTodo();
  }
}

/** Deletes a Comment at once and offers Undo. */
export async function deleteCommentWithUndo(c: Comment): Promise<void> {
  try {
    await deleteComment(c.id);
  } catch {
    notifyError("Couldn't delete the comment");
    return;
  } finally {
    void invalidateTodo();
  }
  notifyUndo('Comment deleted', () => {
    restoreComment(c.id, true)
      .catch(() => notifyError("Couldn't restore the comment"))
      .finally(() => void invalidateTodo());
  });
}
