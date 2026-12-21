import type { Task } from '../../lib/ipc/bindings';
import { urlParam } from '../../lib/router/url-param';

const PARAM = 'task';
/** Closes asked for within this long of each other are one close. */
const CLOSE_DEBOUNCE_MS = 400;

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

  /** Opens a Task. Opening another while one is open swaps it; `via` says whether the sheet itself did. */
  open(id: string, via: 'list' | 'modal' = 'list'): void {
    if (this.id === id) return;
    if (this.id === null) this.#pushed = true;
    this.via = via;
    this.lastId = id;
    this.focusTitle = !this.wantsComment && openedByKeyboard();
    urlParam.set(PARAM, id, this.id !== null);
  }

  /** Opens a Task with the cursor going to its Comment box. */
  openToComment(id: string, via: 'list' | 'modal' = 'list'): void {
    this.wantsComment = true;
    this.open(id, via);
  }

  /** Switches to another Task without adding a history entry. */
  switchTo(id: string): void {
    if (this.id === id || this.#justClosed()) return;
    this.lastId = id;
    this.focusTitle = false;
    this.focusPanel = true;
    urlParam.set(PARAM, id, true);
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
