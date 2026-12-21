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

/** While docked, the content may be this much over the room before the composer goes back inline (px). */
export const RELEASE_MARGIN = 8;

/**
 * Whether the main column's content outgrows it. `content` is the content's natural height (the
 * composer excluded while docked), `client` the scroller's visible height, `dockHeight` the strip
 * under it while the composer is docked in it. Docked, the scroller is `dockHeight` shorter than it
 * will be inline, and the composer is `DOCK_EXTRA` shorter inline than docked; it goes back inline
 * only with `RELEASE_MARGIN` to spare, so a pixel of rounding never flip-flops it.
 */
export const columnOverflows = (
  content: number,
  client: number,
  docked: boolean,
  dockHeight = 0,
): boolean =>
  docked
    ? content + (dockHeight - DOCK_EXTRA) + RELEASE_MARGIN > client + dockHeight
    : content > client;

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
