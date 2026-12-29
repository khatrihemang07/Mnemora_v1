/**
 * The rules of the Journal's writing box when it writes a task comment: what is kept as the draft,
 * what a kept draft restores to, and when leaving asks. Plain functions, so they test without a DOM.
 */
import type { CommentTaskStanding } from '../../lib/router';

/** The draft's key: it holds the `.draft.` marker the kept-drafts file looks for. */
export const COMMENT_DRAFT_KEY = 'journal.draft.comment';

/** The Task a comment is aimed at. */
export interface CommentTarget {
  id: string;
  title: string;
}

/** An unposted comment: its text and the Task it is for (its title is only for the box). */
export interface CommentDraft {
  text: string;
  task: CommentTarget;
}

/** What a kept draft comes back as: aimed at its Task, or waiting for a pick (its Task was deleted). */
export interface RestoredComment {
  target: CommentTarget | null;
  /** The id of a deleted Task, kept while the text waits for another pick. */
  orphan: string | null;
}

type DraftStorage = Pick<Storage, 'getItem' | 'setItem' | 'removeItem'>;

/** The draft for this text on this Task: nothing while the text is blank. */
export function draftOf(text: string, task: CommentTarget | null): CommentDraft | null {
  return text.trim() !== '' && task !== null ? { text, task } : null;
}

const isTarget = (v: unknown): v is CommentTarget =>
  typeof (v as CommentTarget | null)?.id === 'string' &&
  typeof (v as CommentTarget).title === 'string';

/** Reads a stored draft; anything not shaped like one is no draft. */
export function parseDraft(raw: string | null): CommentDraft | null {
  if (raw === null) return null;
  try {
    const found = JSON.parse(raw) as CommentDraft | null;
    return found && typeof found.text === 'string' && isTarget(found.task) ? found : null;
  } catch {
    return null;
  }
}

/** Where a kept draft lands, given how its Task stands now. */
export function restoreOf(draft: CommentDraft, standing: CommentTaskStanding): RestoredComment {
  if (standing.state === 'gone') return { target: null, orphan: draft.task.id };
  return { target: { id: draft.task.id, title: standing.title }, orphan: null };
}

/** Whether a comment has anything to post: text that is not blank, or a file. */
export const canSend = (text: string, hasFiles: boolean): boolean => text.trim() !== '' || hasFiles;

/** Leaving the screen asks only when a task is picked and a comment is written or attached. */
export const needsAsk = (target: CommentTarget | null, text: string, hasFiles: boolean): boolean =>
  target !== null && canSend(text, hasFiles);

/**
 * The draft store over `storage` (the app's kept drafts in production). One comment at a time, so
 * one key; `keep(null)` removes it.
 */
export function commentDrafts(storage: DraftStorage) {
  const quietly = <T>(work: () => T): T | null => {
    try {
      return work();
    } catch {
      return null;
    }
  };
  return {
    keep: (draft: CommentDraft | null): void =>
      void quietly(() =>
        draft === null
          ? storage.removeItem(COMMENT_DRAFT_KEY)
          : storage.setItem(COMMENT_DRAFT_KEY, JSON.stringify(draft)),
      ),
    read: (): CommentDraft | null => quietly(() => parseDraft(storage.getItem(COMMENT_DRAFT_KEY))),
  };
}

export type CommentDrafts = ReturnType<typeof commentDrafts>;

/** How the writing box is left or put away: each one that would finish a Journal line. */
export type BoxExit = 'blur' | 'escape' | 'back' | 'hidden' | 'closing' | 'leave';

/**
 * Whether an exit may finish the box's Journal line (save it, or discard it when cleared). A comment
 * is never finished by an exit: it is already kept as its draft, and only Enter or the tick posts it.
 */
export const exitFinishes = (_exit: BoxExit, commenting: boolean): boolean => !commenting;

/**
 * What closing the New entry box does: `finish` (no task picked: save the Entry as usual), `ask`
 * (a picked task has text or a file: post, discard or keep editing), or `forget` (a picked task with
 * nothing written: close and drop the pick, posting nothing).
 */
export type DismissPlan = 'finish' | 'ask' | 'forget';

export function dismissPlan(
  target: CommentTarget | null,
  text: string,
  hasFiles: boolean,
): DismissPlan {
  if (target === null) return 'finish';
  return needsAsk(target, text, hasFiles) ? 'ask' : 'forget';
}

/** The toast after a comment is posted from the New entry box. */
export const commentAddedMessage = (title: string): string => `Comment added to ${title}`;
