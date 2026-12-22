/**
 * Pure rules of editing a Task's title and notes together (the phone's Edit task view and the
 * desktop modal's one box: what Save and leaving decide, against the stored ones), and the phone's
 * folded Comments summary.
 */
import { titleLimit } from './capture';

/**
 * The Edit task view's state. Changes are exact (no trimming or normalising of what was stored), so
 * opening the view and pressing ← without typing just leaves. A blank title or one over the limit is
 * dirty but not savable.
 */
export function editDecision(
  draft: { title: string; notes: string },
  stored: { title: string; notes: string },
): { titleChanged: boolean; notesChanged: boolean; dirty: boolean; savable: boolean } {
  const titleChanged = draft.title !== stored.title;
  const notesChanged = draft.notes !== stored.notes;
  const dirty = titleChanged || notesChanged;
  const savable = dirty && draft.title.trim() !== '' && !titleLimit(draft.title).over;
  return { titleChanged, notesChanged, dirty, savable };
}

/**
 * What Save does with the desktop's one box: nothing to save closes it, a title that cannot be
 * saved keeps it open.
 */
export const boxSave = (edit: {
  dirty: boolean;
  savable: boolean;
}): 'close' | 'save' | 'blocked' => (!edit.dirty ? 'close' : edit.savable ? 'save' : 'blocked');

/**
 * Whether focus has left the box, so it closes (asking first about changes): not while it is on the
 * box's own fields, in a menu, or in a dialog opened over the Task.
 */
export const focusLeftBox = (at: {
  inBox: boolean;
  inMenu: boolean;
  inOtherDialog: boolean;
}): boolean => !(at.inBox || at.inMenu || at.inOtherDialog);

/** What the folded Comments shows: how many, the newest one, and whether "Show all" is worth it. */
export function commentsSummary<T extends { created_at: number }>(
  comments: T[],
): { count: number; newest: T | null; showAll: boolean } {
  let newest: T | null = null;
  for (const c of comments) if (newest === null || c.created_at >= newest.created_at) newest = c;
  return { count: comments.length, newest, showAll: comments.length > 1 };
}

/** How much of the Comments the phone Task sheet shows in place: folded, or the newest one (all of them are in the Comments sheet). */
export type CommentsMode = 'folded' | 'newest';
