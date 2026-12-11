/**
 * Pure rules of the phone Task sheet: what the Edit task view's Save and ← decide (title and notes
 * against the stored ones), and the folded Comments summary.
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
