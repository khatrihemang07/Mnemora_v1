import {
  type ActivityRowView,
  type ActivityTimeline,
  commands,
  type RecordRef,
} from '../ipc/bindings';
import { unwrap } from '../ipc/unwrap';
import { notify, notifyAction, notifyError } from '../ui/toast';
import { zoneOf } from './queries';
import { newestOwn, pickUndo, redoStillValid, undoneWhat } from './session-undo';
import { undoOutcome } from './undo';
import { undoChange, useInstead } from './undo-actions.svelte';

/** The app opened now: only changes made after this count. */
const since = Date.now();

const PAGE = 50;
/** Pages of the log read looking for one of mine (others' and the AI's rows may sit on top). */
const MAX_PAGES = 4;

/** What ⌘⇧Z would do again, newest last. */
interface Redo {
  /** The Undo that put the change back. */
  record: RecordRef;
  what: string;
}
let redoStack: Redo[] = [];
/** The Undo or Redo this device made last: a newer change means a fresh one, which ends Redo. */
let last: RecordRef | null = null;
let busy = false;

/** The log newest first from the top, up to `MAX_PAGES` pages, stopping once rows predate the app. */
async function readRows(): Promise<ActivityRowView[]> {
  const rows: ActivityRowView[] = [];
  let cursor: string | null = null;
  for (let page = 0; page < MAX_PAGES; page++) {
    const timeline: ActivityTimeline = await unwrap(
      commands.activityPage({}, cursor, PAGE, zoneOf()),
    );
    const fresh = timeline.days.flatMap((d) => d.rows);
    rows.push(...fresh);
    cursor = timeline.next;
    if (cursor === null || (fresh.at(-1)?.at ?? since) < since) break;
  }
  return rows;
}

/** ⌘Z: undoes the latest change of mine on this device since the app opened. */
export async function undoLatest(): Promise<void> {
  await run(async () => {
    const rows = await readRows();
    if (!redoStillValid(newestOwn(rows, since), last)) redoStack = [];
    const row = pickUndo(rows, since);
    if (!row) return notify('Nothing to undo');
    const what = undoneWhat(row);
    const result = await undoChange(row.record, what, { quiet: true });
    if (!result) return;
    last = result.new_record;
    if (result.clashes.length > 0 || result.had_later_edits) {
      // The longer toast names what was replaced and offers to keep it.
      const outcome = undoOutcome(result, row.title.trim() || what);
      notifyAction(outcome.message, outcome.action.label, () => {
        if (outcome.action.kind === 'useInstead')
          void useInstead(result.new_record, outcome.action.fields, what);
        else void redoLatest();
      });
      redoStack = [{ record: result.new_record, what }];
      return;
    }
    redoStack.push({ record: result.new_record, what });
    notifyAction(`Undid: ${what}`, 'Redo', () => void redoLatest());
  });
}

/** ⌘⇧Z: does again the change ⌘Z put back last, unless a fresh change came since. */
export async function redoLatest(): Promise<void> {
  await run(async () => {
    if (!redoStillValid(newestOwn(await readRows(), since), last)) redoStack = [];
    const entry = redoStack.pop();
    if (!entry) return notify('Nothing to redo');
    const result = await undoChange(entry.record, entry.what, { quiet: true });
    if (!result) return;
    last = result.new_record;
    notify(`Redid: ${entry.what}`);
  });
}

/** One at a time: a second key press while one is working is dropped. */
async function run(job: () => Promise<void>): Promise<void> {
  if (busy) return;
  busy = true;
  try {
    await job();
  } catch (failure) {
    notifyError(failure instanceof Error ? failure.message : 'Could not undo that.');
  } finally {
    busy = false;
  }
}
