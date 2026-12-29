import type { ModuleContext } from '../../lib/router';
import { requestFocusComposer } from './launcher.svelte';

/**
 * N, the top bar's "New entry" and the phone's Journal-tab long-press. Off the Journal the New
 * entry sheet opens in place; on it the docked composer takes focus where you are, and the feed does not move.
 */
class NewEntrySheet {
  /** The sheet is open. */
  open = $state(false);

  /** Set by the Journal's writing box while it is there: whether it holds a comment. */
  boxCommenting: (() => boolean) | null = null;

  /**
   * The phone's long-press. On the Journal with a comment in its box, that box takes the focus: a
   * sheet over it would take the comment's text without its files.
   */
  longPress(onJournal: boolean): void {
    this.request(onJournal && (this.boxCommenting?.() ?? false));
  }

  /** `onJournal`: the shell says the Journal is the page on screen. */
  request(onJournal: boolean): void {
    if (onJournal) requestFocusComposer();
    else this.open = true;
  }

  close(): void {
    this.open = false;
  }
}

export const newEntry = new NewEntrySheet();

/** ⌥J: the Journal; when it is already showing, its composer, focused without moving the feed (so ⌥J twice from elsewhere is "write"). */
export function openJournal(ctx: ModuleContext): void {
  if (ctx.isActive('/journal')) requestFocusComposer();
  else ctx.navigate('/journal');
}
