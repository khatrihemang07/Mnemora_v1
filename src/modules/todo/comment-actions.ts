import { copyWithAttachments } from '../../lib/attachments/adapter';
import { loadOwnerAttachments } from '../../lib/attachments/load';
import type { Comment, StagedFile } from '../../lib/ipc/bindings';
import { IpcError } from '../../lib/ipc/unwrap';
import { MINOR_MS, notify, notifyError, notifyUndo } from '../../lib/ui/toast';
import { addComment, deleteComment, editComment, invalidateTodo, restoreComment } from './queries';

const reason = (e: unknown, fallback: string) => (e instanceof IpcError ? e.message : fallback);

/** Adds a Comment (text, files, or both); false (with the reason shown) when it could not be saved, so the text and files stay. */
export async function postComment(
  taskId: string,
  body: string,
  files: StagedFile[] = [],
): Promise<boolean> {
  try {
    await addComment(taskId, body, files);
    return true;
  } catch (e) {
    notifyError(reason(e, "Couldn't add the comment"));
    return false;
  } finally {
    void invalidateTodo();
  }
}

/** Saves an edited Comment (an unchanged or blank one is the caller's to skip); false (with the reason shown) when it could not be saved, so the text stays. */
export async function saveCommentEdit(
  id: string,
  body: string,
  add: StagedFile[] = [],
  remove: string[] = [],
): Promise<boolean> {
  try {
    await editComment(id, body, add, remove);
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

/** Copies a Comment's text, with its files riding along for a paste inside Mnemora. */
export async function copyComment(c: Comment): Promise<void> {
  try {
    await copyWithAttachments(c.body, await loadOwnerAttachments({ kind: 'comment', id: c.id }));
    notify('Copied');
  } catch {
    notifyError("Couldn't copy", MINOR_MS);
  }
}

/**
 * Adds a Comment written in the Journal's box (text, files, or both). Returns the reason it could not
 * be saved, or null when it was; the caller keeps the text and files on a reason.
 */
export async function addCommentFromJournal(
  taskId: string,
  body: string,
  files: StagedFile[] = [],
): Promise<string | null> {
  try {
    await addComment(taskId, body, files);
    return null;
  } catch (e) {
    return reason(e, "Couldn't add the comment");
  } finally {
    void invalidateTodo();
  }
}
