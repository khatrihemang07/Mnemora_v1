import type { QuickAddRequest } from '../../lib/quick-add-request.svelte';
import { viewport } from '../../lib/viewport.svelte';
import { todoSearch } from './search.svelte';

/**
 * Q, and the top bar's "New task". On Mac and web the floating Quick add opens, inside Todo for the
 * view's place (Today, a List, Upcoming's tomorrow) and elsewhere for the Inbox. On a phone, inside
 * Todo the first "+ New task" row on the page is clicked, so the Task inherits that place.
 */
class QuickAdd {
  /** The floating box is open. */
  floating = $state(false);
  /** The day and List the view on screen stands for; Todo's page sets it while it is mounted. */
  viewPlace: (() => { date: string | null; listId: string | null }) | null = null;
  /** It opened over the Task modal, so it needs a modal layer of its own. */
  overModal = $state(false);
  /** The day a Task added in the floating box is due: Home's Add button opens it on today. */
  date = $state<string | null>(null);
  /** The List a Task added in the floating box goes to (the phone's + inside a List). */
  listId = $state<string | null>(null);
  /** The box was opened as the Quick add proper (Q outside Todo, the phone's long-press): what it adds is marked as quick-added in Activity. */
  tagged = $state(false);
  /** Text the box starts with, when another Module asked for it (see `quickAddRequests`). */
  text = $state('');
  /** The source a Task added from such a request is marked with. */
  source = $state<string | null>(null);
  /** The Task the box adds Sub-tasks to ("+ Add sub-task" in the Task sheet); the box then stays open after each add. */
  parent = $state.raw<{ id: string; title: string } | null>(null);
  /** Told which Task was added; its presence means the box was opened by such a request. */
  onadded = $state<((task: { id: string; title: string }) => void) | null>(null);

  /** `inTodo`: the shell says Todo is the page on screen. */
  request(inTodo: boolean): void {
    if (inTodo && !viewport.isPhone) {
      const place = this.viewPlace?.();
      this.openFloating(place?.date ?? null, place?.listId ?? null);
      return;
    }
    // While search covers the page, its rows are not there to click: the floating box opens.
    if (inTodo && !todoSearch.active && typeof document !== 'undefined') {
      const open = document.querySelector<HTMLInputElement>('[data-capture-box] input');
      if (open) {
        open.focus();
        return;
      }
      const row = document.querySelector<HTMLElement>('[data-new-task]');
      if (row) {
        row.click();
        return;
      }
    }
    this.openFloating(null, null, !inTodo);
  }

  /**
   * Opens the floating box, optionally with a day its Tasks are due (Home's Add: today) and a List
   * they go to (the phone's + button takes both from the view it is pressed in).
   */
  openFloating(date: string | null, listId: string | null = null, tagged = false): void {
    this.date = date;
    this.listId = listId;
    this.tagged = tagged;
    this.overModal =
      typeof document !== 'undefined' && document.querySelector('[data-task-sheet]') !== null;
    this.floating = true;
  }

  /** Opens the floating box to add Sub-tasks to `parent`: it stays open for the next one until Esc or Back. */
  openSubtask(parent: { id: string; title: string }): void {
    this.openFloating(null, null, false);
    this.parent = parent;
  }

  /** Opens the floating box for another Module: pre-filled, the Task marked with its source. */
  openWith(request: QuickAddRequest): void {
    this.openFloating(null, null, false);
    this.text = request.text;
    this.source = request.source;
    this.onadded = request.onadded;
  }

  close(): void {
    this.text = '';
    this.source = null;
    this.onadded = null;
    this.parent = null;
    this.floating = false;
    this.date = null;
    this.listId = null;
    this.tagged = false;
  }
}

export const quickAdd = new QuickAdd();
