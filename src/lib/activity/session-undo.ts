import { type BareKeyEvent, type BareKeyScene, isTypingTarget } from '../bare-key';
import type { ActivityRowView, RecordRef } from '../ipc/bindings';
import { changeText, recordKey } from './undo';

/**
 * ⌘Z / ⌘⇧Z: undo and redo of the person's own changes on this device since the app opened. The
 * rules live here; `session-undo.svelte.ts` reads the Activity log and calls the Undo command.
 *
 * Whose change counts: made on this device, since the app opened, by the person (typed, the
 * widget, Quick add, a fixed Next action). The AI's changes, the app's own and Undo rows do not:
 * the AI's carry their own Undo in Activity, and a change another device made is not "mine here".
 */

/** Sources that are not the person's own hand. */
const NOT_MINE = new Set(['ai', 'automatic', 'undo']);

/** The newest change that ⌘Z puts back, from `rows` (newest first), or none. */
export function pickUndo(rows: readonly ActivityRowView[], since: number): ActivityRowView | null {
  return (
    rows.find(
      (r) =>
        r.this_device &&
        r.at >= since &&
        r.undoable &&
        !r.undone &&
        r.undoes === null &&
        !(r.source && NOT_MINE.has(r.source)),
    ) ?? null
  );
}

/** Pages of the log read at most, looking for one of mine: a safety stop, not the usual end. */
export const MAX_PAGES = 50;

/**
 * Whether to read another page of the log (newest first): there is one (`cursor`), the page just
 * read still holds rows from this session (`oldestAt`, none when it was empty), and the safety stop
 * has not been reached. Others' and the AI's rows may fill any number of pages above mine.
 */
export function keepReading(
  cursor: string | null,
  oldestAt: number | undefined,
  since: number,
  pagesRead: number,
): boolean {
  return cursor !== null && (oldestAt ?? since) >= since && pagesRead < MAX_PAGES;
}

/** The newest row this device made since `since`, whatever made it: what a fresh change looks like. */
export function newestOwn(rows: readonly ActivityRowView[], since: number): RecordRef | null {
  return rows.find((r) => r.this_device && r.at >= since)?.record ?? null;
}

/** Redo holds only while the newest change here is our own last Undo or Redo: a fresh change ends it. */
export function redoStillValid(newest: RecordRef | null, last: RecordRef | null): boolean {
  return newest !== null && last !== null && recordKey(newest) === recordKey(last);
}

/** What a toast calls a change: its words and the item, "Moved to Mon “Buy milk”". */
export function undoneWhat(row: Pick<ActivityRowView, 'label' | 'detail' | 'title'>): string {
  const text = changeText(row);
  const title = row.title.trim();
  return title ? `${text} “${title.length > 40 ? `${title.slice(0, 39)}…` : title}”` : text;
}

type KeyLike = Pick<KeyboardEvent, 'key' | 'code' | 'metaKey' | 'ctrlKey' | 'altKey' | 'shiftKey'> &
  Pick<BareKeyEvent, 'repeat' | 'isComposing' | 'defaultPrevented'>;

/**
 * Whether `e` is ⌘Z (undo) or ⌘⇧Z (redo; Ctrl off a Mac) that may act now. Inside a text field the
 * key stays the editor's own text undo; nothing acts while a dialog or menu is open or an IME is
 * composing.
 */
export function sessionKeyAction(
  e: KeyLike,
  mac: boolean,
  scene: BareKeyScene,
): 'undo' | 'redo' | null {
  if (mac ? !e.metaKey || e.ctrlKey : !e.ctrlKey || e.metaKey) return null;
  if (e.altKey || e.repeat || e.isComposing || e.defaultPrevented) return null;
  if (e.code !== 'KeyZ' && e.key.toLowerCase() !== 'z') return null;
  if (scene.overlayOpen || isTypingTarget(scene.target)) return null;
  return e.shiftKey ? 'redo' : 'undo';
}
