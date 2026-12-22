import type { Task } from '../../lib/ipc/bindings';
import { urlParam } from '../../lib/router/url-param';

const PARAM = 'task';
/** Closes asked for within this long of each other are one close. */
const CLOSE_DEBOUNCE_MS = 400;
/** How long the router's own step forward takes to land. */
const BACK_SETTLE_MS = 100;

/** Whether what has focus got it from the keyboard (a Task row reached with ↑↓ or Tab), not a click or tap. */
const openedByKeyboard = (): boolean => {
  const active = document.activeElement;
  return (
    active instanceof HTMLElement && active !== document.body && active.matches(':focus-visible')
  );
};

/**
 * Which Task is open in the sheet. It lives in the URL (`/todo?task=‹id›`), so a reload or a link
 * opens it again and Android Back closes it: opening pushes a history entry, closing steps back
 * over it. Moving to the previous or next Task swaps the entry instead of piling them up. The
 * sheet itself reports the Task it shows (`task`), for the keys that act on it.
 */
class TaskSheetState {
  /** The open Task's id, or none. */
  readonly id = $derived(urlParam.get(PARAM));
  /** The open Task as the sheet last loaded it. */
  task = $state.raw<Task | null>(null);
  /** Set by 💬 and C: the sheet puts the cursor in its Comment box once the Task has loaded, then clears it. */
  wantsComment = $state(false);
  /** Set when the sheet was opened (or stepped) by the keyboard: it puts a visible focus on the title once loaded. */
  focusTitle = $state(false);
  /** Set when the sheet stepped to another Task (↑ ↓, ⌘↑ ⌘↓): focus stays on the modal itself, so Esc closes it. */
  focusPanel = $state(false);
  /**
   * How the open Task was reached. 'modal': from inside the sheet (a Sub-task row, the parent pill),
   * so ↑ ↓ walk its siblings. 'list': from a list row, so ↑ ↓ walk the list's visible order.
   */
  via = $state<'list' | 'modal'>('list');
  /** The Task the sheet showed last, so closing can hand the Focus ring to it (not to the one first opened). */
  lastId: string | null = null;
  /** Whether opening pushed the entry that closing should step back over. */
  #pushed = false;
  /** When the last close began: Esc and the editor can both ask for one, and only the first counts. */
  #closedAt = 0;
  /**
   * Set by the open Task's editor and asked before another Task takes its place: true to go at once,
   * or a promise while it asks Save / Discard / Keep editing.
   */
  guard: (() => boolean | Promise<boolean>) | null = null;

  /** Opens a Task. Opening another while one is open swaps it; `via` says whether the sheet itself did. */
  open(id: string, via: 'list' | 'modal' = 'list'): void {
    this.#open(id, via, false);
  }

  /** Opens a Task with the cursor going to its Comment box. */
  openToComment(id: string, via: 'list' | 'modal' = 'list'): void {
    this.#open(id, via, true);
  }

  #open(id: string, via: 'list' | 'modal', comment: boolean): void {
    if (this.id === id) {
      if (comment) this.wantsComment = true;
      return;
    }
    // Read now: a question in between moves the focus.
    const byKeyboard = openedByKeyboard();
    this.#unlessKept(() => {
      if (comment) this.wantsComment = true;
      if (this.id === null) this.#pushed = true;
      this.via = via;
      this.lastId = id;
      this.focusTitle = !this.wantsComment && byKeyboard;
      urlParam.set(PARAM, id, this.id !== null);
    });
  }

  /** Switches to another Task without adding a history entry. */
  switchTo(id: string): void {
    if (this.id === id || this.#justClosed()) return;
    this.#unlessKept(() => {
      this.lastId = id;
      this.focusTitle = false;
      this.focusPanel = true;
      urlParam.set(PARAM, id, true);
    });
  }

  /** For a link out of the modal (a toast's List): closes it once the Task may be left, then goes. */
  leaveFor(go: () => void): void {
    this.#unlessKept(() => {
      // With nothing open this is a no-op.
      this.close();
      go();
    });
  }

  /** Runs `go` once the open Task may be left. */
  #unlessKept(go: () => void): void {
    const may = this.id === null ? true : (this.guard?.() ?? true);
    if (may === true) go();
    else if (may !== false) void may.then((leave) => leave && go());
  }

  /** A close of our own is stepping back over the history: that is not the user going Back. */
  get closingNow(): boolean {
    return this.#justClosed();
  }

  /**
   * Back was refused: puts `id` back in the URL. Where the router can step forward again it does so
   * itself; over the entry opening pushed (which it does not count) nothing else would.
   */
  stay(id: string): void {
    setTimeout(() => {
      if (new URLSearchParams(location.search).get(PARAM) !== id) urlParam.set(PARAM, id);
    }, BACK_SETTLE_MS);
  }

  #justClosed(): boolean {
    return Date.now() - this.#closedAt < CLOSE_DEBOUNCE_MS;
  }

  /** Closes the sheet: back over the entry opening pushed, else drop the parameter. */
  close(): void {
    if (this.id === null || this.#justClosed()) return;
    this.#closedAt = Date.now();
    this.wantsComment = false;
    this.focusTitle = false;
    this.focusPanel = false;
    this.via = 'list';
    if (this.#pushed) {
      this.#pushed = false;
      history.back();
    } else {
      urlParam.delete(PARAM, true);
    }
  }
}

export const taskSheet = new TaskSheetState();
