/** Pure rules of the desktop Comment composer (`CommentsSection`). */

/**
 * The composer is pinned (docked) to the bottom of the main column only when the Task has comments
 * and the column's content is taller than the column, i.e. it scrolls. Otherwise it sits right after
 * the last Comment.
 */
export const pinsComposer = (commentCount: number, overflows: boolean): boolean =>
  commentCount > 0 && overflows;

/** The dock is this much taller than the composer inline (its bottom padding), in px. */
export const DOCK_EXTRA = 16;

/**
 * Whether the main column's content outgrows it, from the scroller's own sizes. While the composer
 * is docked it is out of the scroller and the dock is `DOCK_EXTRA` taller than it was inline, so the
 * column must have that much to spare before the composer may come back inline (no flip-flop).
 */
export const columnOverflows = (
  scrollHeight: number,
  clientHeight: number,
  docked: boolean,
): boolean => (docked ? clientHeight - scrollHeight < DOCK_EXTRA : scrollHeight > clientHeight);

/** A Comment is text or files; blank text with no files is not sent. */
export const canSendComment = (draft: string, hasFiles: boolean): boolean =>
  draft.trim() !== '' || hasFiles;

/** What a key does in the open composer: ↵ posts, ⇧↵ is a line break (the field's own), Esc collapses. */
export function composerKey(e: {
  key: string;
  shift: boolean;
  composing: boolean;
}): 'send' | 'collapse' | null {
  if (e.key === 'Enter' && !e.shift && !e.composing) return 'send';
  if (e.key === 'Escape') return 'collapse';
  return null;
}

/** Closing the box: straight away when empty, else ask (Post / Discard / Keep editing). */
export const leaveDecision = (draft: string, hasFiles: boolean): 'collapse' | 'ask' =>
  canSendComment(draft, hasFiles) ? 'ask' : 'collapse';
