import type { ModuleContext } from '../../lib/router';
import { requestCompose } from './launcher.svelte';

/**
 * N, the top bar's "New entry" and the phone's Journal-tab long-press. Off the Journal the New
 * entry sheet opens in place; on it the docked composer takes focus instead.
 */
class NewEntrySheet {
  /** The sheet is open. */
  open = $state(false);

  /** `onJournal`: the shell says the Journal is the page on screen. */
  request(onJournal: boolean): void {
    if (onJournal) requestCompose();
    else this.open = true;
  }

  close(): void {
    this.open = false;
  }
}

export const newEntry = new NewEntrySheet();

/** J: the Journal; when it is already showing, its composer (so J J from elsewhere is "write"). */
export function openJournal(ctx: ModuleContext): void {
  if (ctx.isActive('/journal')) requestCompose();
  else ctx.navigate('/journal');
}
