import { fieldName, valueText } from '../../lib/activity/undo';
import type { ChangeMade, RecordRef } from '../../lib/ipc/bindings';
import type { TimeFormat } from '../../lib/time/format';
import { formatHm } from '../../lib/ui/when-time';

const VERBS: Record<string, string> = {
  created: 'Created',
  changed: 'Changed',
  done: 'Completed',
  wont_do: 'Marked won’t do',
  reopened: 'Reopened',
  rescheduled: 'Rescheduled',
  moved: 'Moved',
  appended: 'Added to',
  rewrote: 'Rewrote',
  deleted: 'Deleted',
};

/** What a change's entity is called in a line. */
const ENTITY: Record<string, string> = { todo_task: 'Task', journal_entry: 'Entry' };

/** "Created Task “Call dentist” · Tomorrow": the verb, the thing, then what changed. */
export function changeLine(change: ChangeMade, format: TimeFormat): string {
  const verb = VERBS[change.verb] ?? fieldName(change.verb);
  const entity = ENTITY[change.entity] ?? 'item';
  const head = `${verb} ${entity} “${change.title}”`;
  return change.detail ? `${head} · ${detailText(change.detail, format)}` : head;
}

/** A day, and the time of day written after it, if any. */
const ISO_IN_TEXT = /(\d{4}-\d{2}-\d{2})( \d{2}:\d{2})?/g;

/**
 * A change's detail with every day and time written the way the app writes them:
 * "Due 2026-12-23 21:30" is "Due Wed 23 Dec 9:30 PM".
 */
export const detailText = (detail: string, format: TimeFormat): string =>
  detail.replace(ISO_IN_TEXT, (_, day: string, time?: string) =>
    time ? `${valueText(day)} ${formatHm(time.trim(), format)}` : valueText(day),
  );

/**
 * Where a change's row opens: the Task, or the Entry on its Page. An Entry's date comes with the
 * change; one kept before that was recorded opens the Journal at the Entry's id alone, which the
 * Journal only follows with a date, so it just opens the Journal.
 */
export function changeLink(change: ChangeMade): string {
  const id = encodeURIComponent(change.id);
  if (change.module === 'todo') return `mnemora://todo?view=all&task=${id}`;
  return change.date
    ? `mnemora://journal?date=${change.date}&entry=${id}`
    : `mnemora://journal?entry=${id}`;
}

/** The card's heading: "Changed 3 things" (or "1 thing"). */
export const changesHeading = (count: number): string =>
  `Changed ${count} ${count === 1 ? 'thing' : 'things'}`;

/** A change that can be undone: it has a record. */
export const hasRecord = (change: ChangeMade): change is ChangeMade & { record: RecordRef } =>
  change.record !== null;

/** Undo all runs the changes newest first, and only the ones not undone yet. */
export function undoAllOrder(
  changes: readonly ChangeMade[],
  undone: ReadonlySet<string>,
): ChangeMade[] {
  return changes
    .filter(hasRecord)
    .filter((c) => !undone.has(`${c.record.device}/${c.record.seq ?? ''}`))
    .reverse();
}
