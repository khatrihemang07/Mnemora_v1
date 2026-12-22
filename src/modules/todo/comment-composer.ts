/** Pure rules of writing a Comment (`CommentsSection`; the phone's `CommentsSheet` for an edit). */
import { followField } from './task-edit-view';

/** A Comment is text or files; blank text with no files is not sent. */
export const canSendComment = (draft: string, hasFiles: boolean): boolean =>
  draft.trim() !== '' || hasFiles;

/**
 * What saving an edited Comment writes, by the Task editor's rule: `base` is the text the edit
 * opened on, so an untouched draft takes the newest `stored` text and is never written back over it.
 * Null when there is nothing to write.
 */
export function commentSave(
  draft: string,
  base: string,
  stored: string,
  filesChanged: boolean,
): string | null {
  const text = followField(draft, base, stored).draft.trim();
  return !filesChanged && text === stored.trim() ? null : text;
}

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
