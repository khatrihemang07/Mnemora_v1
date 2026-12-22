/**
 * Pure rules of editing a Task's title and notes together (the phone's Edit task view and the
 * desktop modal's one box: what Save and leaving decide, against the stored ones), and the phone's
 * folded Comments summary.
 */
import { titleLimit } from './capture';

/** The two texts that are edited together. */
export interface EditedText {
  title: string;
  notes: string;
}

/**
 * The state of an edit of title and notes. A field is changed when the user changed it from `base`,
 * what the editor opened on, and it still differs from what is `stored` now: a newer value that
 * arrived meanwhile is not a change to write back. Changes are exact (no trimming or normalising),
 * so opening and pressing ← without typing just leaves. A blank title or one over the limit is dirty
 * but not savable.
 */
export function editDecision(
  draft: EditedText,
  stored: EditedText,
  base: EditedText = stored,
): { titleChanged: boolean; notesChanged: boolean; dirty: boolean; savable: boolean } {
  const titleChanged = draft.title !== base.title && draft.title !== stored.title;
  const notesChanged = draft.notes !== base.notes && draft.notes !== stored.notes;
  const dirty = titleChanged || notesChanged;
  const savable = dirty && draft.title.trim() !== '' && !titleLimit(draft.title).over;
  return { titleChanged, notesChanged, dirty, savable };
}

/** `followStored` for one field. */
export function followField(
  draft: string,
  base: string,
  stored: string,
): { draft: string; base: string } {
  return draft === base || draft === stored ? { draft: stored, base: stored } : { draft, base };
}

/**
 * An open editor when the stored text changes under it: a field the user has not changed follows the
 * newest value; a changed one stays, so Save writes the user's text.
 */
export function followStored(
  draft: EditedText,
  base: EditedText,
  stored: EditedText,
): { draft: EditedText; base: EditedText } {
  const title = followField(draft.title, base.title, stored.title);
  const notes = followField(draft.notes, base.notes, stored.notes);
  return {
    draft: { title: title.draft, notes: notes.draft },
    base: { title: title.base, notes: notes.base },
  };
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
 * box's own fields, in a menu, or in a dialog opened over the Task. Nor for a press on the modal's
 * scrim (`onScrim`): closing the modal asks about the changes itself, and then goes. A second
 * question from the box would be answered first and leave the modal open.
 */
export const focusLeftBox = (at: {
  inBox: boolean;
  inMenu: boolean;
  inOtherDialog: boolean;
  onScrim: boolean;
}): boolean => !(at.inBox || at.inMenu || at.inOtherDialog || at.onScrim);

/**
 * Where Home or End puts the selection in the desktop box's title (`[start, end, direction]`), or
 * null for any other key. Left to the browser on a Mac, they scroll the modal (the box slides under
 * its header) and do not move the caret. The title is one line of text, so its ends are the line's.
 */
export function titleEdgeKey(
  e: Pick<KeyboardEvent, 'key' | 'shiftKey' | 'metaKey' | 'ctrlKey' | 'altKey'>,
  at: {
    selectionStart: number;
    selectionEnd: number;
    selectionDirection: 'forward' | 'backward' | 'none';
    length: number;
  },
): [number, number, 'forward' | 'backward' | 'none'] | null {
  if ((e.key !== 'Home' && e.key !== 'End') || e.metaKey || e.ctrlKey || e.altKey) return null;
  const to = e.key === 'Home' ? 0 : at.length;
  if (!e.shiftKey) return [to, to, 'none'];
  const anchor = at.selectionDirection === 'backward' ? at.selectionEnd : at.selectionStart;
  return [Math.min(anchor, to), Math.max(anchor, to), to < anchor ? 'backward' : 'forward'];
}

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
