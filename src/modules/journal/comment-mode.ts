/**
 * The rules of the Journal's writing box when it writes a task comment: what is kept as the draft,
 * what a kept draft restores to, and when leaving asks. Plain functions, so they test without a DOM.
 */
import type { CommentTaskStanding } from '../../lib/router';

/** The draft's key: it holds the `.draft.` marker the kept-drafts file looks for. */
export const COMMENT_DRAFT_KEY = 'journal.draft.comment';
/** A kept comment the box has not shown, set aside while another one is written. */
export const WAITING_DRAFT_KEY = 'journal.draft.comment-waiting';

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

/**
 * Leaving the screen asks only when the box holds a comment (`CommentMode.comment`: picked, or
 * waiting for another Task) that is written or attached.
 */
export const needsAsk = (comment: CommentTarget | null, text: string, hasFiles: boolean): boolean =>
  comment !== null && canSend(text, hasFiles);

/**
 * The draft store over `storage` (the app's kept drafts in production). `keep` writes the box's
 * comment (`keep(null)` removes it); `setAside` moves a kept one the box has not shown out of its
 * way, and `read` brings that one back once there is no other.
 */
export function commentDrafts(storage: DraftStorage) {
  const quietly = <T>(work: () => T): T | null => {
    try {
      return work();
    } catch {
      return null;
    }
  };
  const get = (key: string) => quietly(() => storage.getItem(key));
  return {
    setAside: (): void =>
      void quietly(() => {
        const kept = get(COMMENT_DRAFT_KEY);
        if (kept === null || get(WAITING_DRAFT_KEY) !== null) return;
        storage.setItem(WAITING_DRAFT_KEY, kept);
        storage.removeItem(COMMENT_DRAFT_KEY);
      }),
    keep: (draft: CommentDraft | null): void =>
      void quietly(() =>
        draft === null
          ? storage.removeItem(COMMENT_DRAFT_KEY)
          : storage.setItem(COMMENT_DRAFT_KEY, JSON.stringify(draft)),
      ),
    read: (): CommentDraft | null => {
      const kept = parseDraft(get(COMMENT_DRAFT_KEY));
      if (kept) return kept;
      const waiting = parseDraft(get(WAITING_DRAFT_KEY));
      if (waiting) {
        quietly(() => {
          storage.setItem(COMMENT_DRAFT_KEY, JSON.stringify(waiting));
          storage.removeItem(WAITING_DRAFT_KEY);
        });
      }
      return waiting;
    },
  };
}

export type CommentDrafts = ReturnType<typeof commentDrafts>;

/**
 * Empties the box's files after a comment is posted or discarded. The composer's list is cleared at
 * once, not on the next effect run: the box may close straight away, and a stale list would save
 * those files as a Journal line.
 */
export function clearBoxFiles<F>(
  pending: { clear: () => void; readonly ready: F[] },
  composer: { files: F[] },
): void {
  pending.clear();
  composer.files = pending.ready;
}

/**
 * The box lets go of a comment without posting or discarding it (the New entry sheet takes over, or
 * Todo goes off) and writes Journal lines again. Its files go aside with the comment: left in the
 * box they would be saved as a Journal line on the way out. Returns the files the box holds now.
 */
export function parkBox<F, P extends { readonly hasFiles: boolean; readonly ready: F[] }>(
  mode: { park: (files: P | null, written: boolean) => void },
  pending: P,
  composer: { files: F[] },
  text: string,
  fresh: () => P,
): P {
  const holding = pending.hasFiles;
  mode.park(holding ? pending : null, text.trim() !== '');
  const next = holding ? fresh() : pending;
  composer.files = next.ready;
  return next;
}

/** How the writing box is left or put away: each one that would finish a Journal line. */
export type BoxExit = 'blur' | 'escape' | 'back' | 'hidden' | 'closing' | 'leave';

/**
 * Whether an exit may finish the box's Journal line (save it, or discard it when cleared). A comment
 * is never finished by an exit: it is already kept as its draft, and only Enter or the tick posts it.
 */
export const exitFinishes = (_exit: BoxExit, commenting: boolean): boolean => !commenting;

/**
 * Whether the box's blur finishes its Journal line. Opening the task picker moves the focus out of
 * the box on purpose, so that blur keeps the text (an Entry cleared by "/" is not discarded here).
 */
export const blurFinishes = (commenting: boolean, pickerOpen: boolean): boolean =>
  exitFinishes('blur', commenting) && !pickerOpen;

/**
 * What closing the New entry box does: `finish` (no comment: save the Entry as usual), `ask` (a
 * comment with text or a file: post, discard or keep editing), or `forget` (a comment with nothing
 * written: close and drop it, posting nothing).
 */
export type DismissPlan = 'finish' | 'ask' | 'forget';

export function dismissPlan(
  comment: CommentTarget | null,
  text: string,
  hasFiles: boolean,
): DismissPlan {
  if (comment === null) return 'finish';
  return needsAsk(comment, text, hasFiles) ? 'ask' : 'forget';
}

/** The toast after a comment is posted from the New entry box. */
export const commentAddedMessage = (title: string): string => `Comment added to ${title}`;

/** What the New entry box's dismiss does, with each effect passed in (the sheet supplies them). */
export interface DismissEffects {
  /** Saves the Journal line (no task picked). */
  finish: () => Promise<void>;
  /** The question for a written comment: post, discard or keep editing. */
  ask: () => Promise<CommentLeaveAnswer>;
  post: () => Promise<void>;
  /** Drops the comment's text and attachments. */
  discard: () => void;
  /** Forgets the comment's task. */
  cancel: () => void;
  close: () => void;
}

export type CommentLeaveAnswer = 'post' | 'discard' | 'keep';

/**
 * Esc or a click outside the New entry box. No comment: finish (as before). A comment with nothing
 * written: forget it and close. A comment with text or files: ask; Post posts (the sheet
 * closes after a post), Discard drops and closes, Keep editing does nothing.
 */
export async function runDismiss(
  comment: CommentTarget | null,
  text: string,
  hasFiles: boolean,
  fx: DismissEffects,
): Promise<void> {
  const plan = dismissPlan(comment, text, hasFiles);
  if (plan === 'finish') return fx.finish();
  if (plan === 'forget') {
    fx.cancel();
    fx.close();
    return;
  }
  const answer = await fx.ask();
  if (answer === 'post') await fx.post();
  else if (answer === 'discard') {
    fx.discard();
    fx.close();
  }
}

/**
 * Whether the New entry sheet may close by any way out (Esc, the scrim, Back, a pull). It is asked
 * before the sheet slides away, so "Keep editing" leaves it on screen. A comment with text or
 * files asks; Post closes only when the post worked (a failed post keeps the text and the sheet).
 */
export async function mayCloseSheet(
  comment: CommentTarget | null,
  text: string,
  hasFiles: boolean,
  fx: {
    ask: () => Promise<CommentLeaveAnswer>;
    /** True when the comment was posted. */
    post: () => Promise<boolean>;
    discard: () => void;
  },
): Promise<boolean> {
  if (dismissPlan(comment, text, hasFiles) !== 'ask') return true;
  const answer = await fx.ask();
  if (answer === 'keep') return false;
  if (answer === 'discard') {
    fx.discard();
    return true;
  }
  return fx.post();
}
