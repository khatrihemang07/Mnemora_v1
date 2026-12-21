/** Pure rules of the desktop Comment composer (`CommentsSection`). */

/** The composer is pinned to the bottom of the main column once the Task has comments. */
export const pinsComposer = (commentCount: number): boolean => commentCount > 0;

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
