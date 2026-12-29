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
  /** A post is in flight: the box takes no typing and no second post until it ends. */
  sending = $state(false);
  /** The kept draft is the comment in this box (written or brought back here), so it may change it. */
  #shown = false;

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
    this.#keep(text);
  }

  /** Every change of the text: the draft follows it, and blank text keeps nothing. */
  input(text: string): void {
    this.#keep(text);
  }

  /** Back to Journal lines. The caller turns the text into one. */
  cancel(): void {
    if (this.#shown) this.#drafts.keep(null);
    this.park();
  }

  /** Todo went off: the comment waits in its draft and the box shows Journal lines again. */
  park(): void {
    this.#shown = false;
    this.target = null;
    this.orphan = null;
    this.error = null;
  }

  /**
   * Brings a kept comment back: its text (the box shows it) and its Task, or the wait for a pick if
   * the Task was deleted. Null when there is nothing to bring back, Todo is off, the Task could not
   * be read yet, or the box is no longer `empty` once it has been (the draft stays).
   */
  async restore(empty: () => boolean = () => true): Promise<string | null> {
    const contribution = this.#contribution();
    const draft = this.#drafts.read();
    if (!contribution || !draft) return null;
    let standing: CommentTaskStanding;
    try {
      standing = await contribution.standing(draft.task.id);
    } catch {
      return null;
    }
    if (this.commenting || !empty()) return null;
    const found = restoreOf(draft, standing);
    this.#shown = true;
    this.target = found.target;
    this.orphan = found.orphan;
    this.error = null;
    return draft.text;
  }

  /** Posts the comment to the picked Task; true when it was posted and the box is back to Journal lines. */
  async send(text: string, files: StagedFile[] | (() => Promise<StagedFile[]>)): Promise<boolean> {
    const task = this.target;
    const contribution = this.#contribution();
    if (!task || !contribution || this.sending) return false;
    this.error = null;
    this.sending = true;
    let reason: string | null;
    try {
      // Files still being read join the comment, so they are asked for once the box is locked.
      const ready = typeof files === 'function' ? await files() : files;
      if (!canSend(text, ready.length > 0)) return false;
      reason = await contribution.post(task.id, text.trim(), ready);
    } catch (e) {
      reason = e instanceof Error ? e.message : "Couldn't add the comment";
    } finally {
      this.sending = false;
    }
    if (reason !== null) {
      this.error = reason;
      return false;
    }
    this.cancel();
    return true;
  }

  #keep(text: string): void {
    const draft = draftOf(text, this.target ?? this.#orphanRef());
    if (!this.#shown) {
      // Nothing written here yet: a kept comment this box never showed is left as it is.
      if (draft === null) return;
      this.#drafts.setAside();
      this.#shown = true;
    }
    this.#drafts.keep(draft);
  }

  #orphanRef(): CommentTarget | null {
    return this.orphan === null ? null : { id: this.orphan, title: '' };
  }
}

/** The question asked before leaving a comment that is written or attached: post, discard or keep editing. */
export class CommentLeaveQuestion {
  open = $state(false);
  #resolve: ((answer: CommentLeaveAnswer) => void) | undefined;
  #asked: Promise<CommentLeaveAnswer> | null = null;

  /** `onkeep` follows "Keep editing" (the host gives the writing box the focus back). */
  constructor(private readonly onkeep?: () => void) {}

  /** Asking while the question is up joins it: one answer settles every asker. */
  ask(): Promise<CommentLeaveAnswer> {
    this.open = true;
    this.#asked ??= new Promise((resolve) => {
      this.#resolve = resolve;
    });
    return this.#asked;
  }

  answer(a: CommentLeaveAnswer): void {
    this.open = false;
    this.#resolve?.(a);
    this.#resolve = undefined;
    this.#asked = null;
    if (a === 'keep') this.onkeep?.();
  }
}
