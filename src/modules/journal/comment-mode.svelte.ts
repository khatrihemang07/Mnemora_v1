/**
 * The writing box's comment mode: which Task the box is aimed at, the draft kept as the text is
 * written, and posting. It never posts on its own: only `send` posts, and only when asked to.
 * Typed text lives in the box (EntryComposer); this holds the Task and the draft.
 */
import type { StagedFile } from '../../lib/ipc/bindings';
import type {
  CommentTaskRef,
  CommentTaskStanding,
  JournalCommentsContribution,
} from '../../lib/router';
import {
  type CommentDrafts,
  type CommentLeaveAnswer,
  type CommentTarget,
  canSend,
  draftOf,
  restoreOf,
} from './comment-mode';

export class CommentMode {
  /** The Task the box is aimed at; null while writing Journal lines (or waiting for a pick). */
  target = $state<CommentTarget | null>(null);
  /** The Task of a kept comment was deleted: its text waits for a pick, or a cancel. */
  orphan = $state<string | null>(null);
  /** Why the last post failed; the text and files stay in the box. */
  error = $state<string | null>(null);

  readonly #contribution: () => JournalCommentsContribution | null;
  readonly #drafts: CommentDrafts;
  /** A post is in flight: a second Enter or tick waits for it instead of posting the same text again. */
  #sending = false;

  /** `contribution` is Todo's while Todo is on, null while it is off. */
  constructor(contribution: () => JournalCommentsContribution | null, drafts: CommentDrafts) {
    this.#contribution = contribution;
    this.#drafts = drafts;
  }

  /** The box is writing a comment (aimed at a Task, or waiting for a pick). */
  get commenting(): boolean {
    return this.target !== null || this.orphan !== null;
  }

  /** Todo's rows for the picker, read when it opens. */
  openTasks(): Promise<CommentTaskRef[]> {
    const c = this.#contribution();
    return c ? c.openTasks() : Promise.resolve([]);
  }

  /** The picker's rows for the typed words, by Todo's rules. */
  pickerRows(tasks: CommentTaskRef[], query: string, today: string): CommentTaskRef[] {
    return this.#contribution()?.pickerRows(tasks, query, today) ?? [];
  }

  /** Aims the box at `task`, keeping `text` as the draft. The caller drops any Entry afterwards. */
  pick(task: CommentTarget, text: string): void {
    this.target = task;
    this.orphan = null;
    this.error = null;
    // Blank text keeps nothing new, and leaves a kept comment that is not back in the box alone.
    if (text.trim() !== '') this.#keep(text);
  }

  /** Every change of the text: the draft follows it, and blank text keeps nothing. */
  input(text: string): void {
    this.#keep(text);
  }

  /** Back to Journal lines. The caller turns the text into one. */
  cancel(): void {
    this.target = null;
    this.orphan = null;
    this.error = null;
    this.#drafts.keep(null);
  }

  /** Todo went off: the comment waits in its draft and the box shows Journal lines again. */
  park(): void {
    this.target = null;
    this.orphan = null;
    this.error = null;
  }

  /**
   * Brings a kept comment back: its text (the box shows it) and its Task, or the wait for a pick if
   * the Task was deleted. Null when there is nothing to bring back, Todo is off, or the Task could
   * not be read yet (the draft stays).
   */
  async restore(): Promise<string | null> {
    const contribution = this.#contribution();
    const draft = this.#drafts.read();
    if (!contribution || !draft) return null;
    let standing: CommentTaskStanding;
    try {
      standing = await contribution.standing(draft.task.id);
    } catch {
      return null;
    }
    const found = restoreOf(draft, standing);
    this.target = found.target;
    this.orphan = found.orphan;
    this.error = null;
    return draft.text;
  }

  /** Posts the comment to the picked Task; true when it was posted and the box is back to Journal lines. */
  async send(text: string, files: StagedFile[]): Promise<boolean> {
    const task = this.target;
    const contribution = this.#contribution();
    if (!task || !contribution || this.#sending || !canSend(text, files.length > 0)) return false;
    this.error = null;
    this.#sending = true;
    let reason: string | null;
    try {
      reason = await contribution.post(task.id, text.trim(), files);
    } catch (e) {
      reason = e instanceof Error ? e.message : "Couldn't add the comment";
    } finally {
      this.#sending = false;
    }
    if (reason !== null) {
      this.error = reason;
      return false;
    }
    this.cancel();
    return true;
  }

  #keep(text: string): void {
    this.#drafts.keep(draftOf(text, this.target ?? this.#orphanRef()));
  }

  #orphanRef(): CommentTarget | null {
    return this.orphan === null ? null : { id: this.orphan, title: '' };
  }
}

/** The question asked before leaving a comment that is written or attached: post, discard or keep editing. */
export class CommentLeaveQuestion {
  open = $state(false);
  #resolve: ((answer: CommentLeaveAnswer) => void) | undefined;

  ask(): Promise<CommentLeaveAnswer> {
    this.open = true;
    return new Promise((resolve) => {
      this.#resolve = resolve;
    });
  }

  answer(a: CommentLeaveAnswer): void {
    this.open = false;
    this.#resolve?.(a);
    this.#resolve = undefined;
  }
}
