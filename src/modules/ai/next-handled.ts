import type {
  ActivityRowView,
  Handled,
  HandledAction,
  HandledTarget,
  NextItem,
  Proposal,
  ReflectionKind,
  TaskChange,
} from '../../lib/ipc/bindings';
import { addDays, periodLabel, reflectionId, weekdayOf } from './reflection-period';

/** Which Reflection (or So far) a Next item is shown in: what its actions are marked with and linked to. */
export interface NextContext {
  kind: ReflectionKind;
  /** The period's first day, `YYYY-MM-DD`. */
  start: string;
  /** For a So far (not kept): the local time it was written as of, `HH:MM`. */
  soFarAt: string | null;
  /** Today, `YYYY-MM-DD`. */
  today: string;
}

/** A day as a short word for a button: today, tomorrow, a weekday within the week, else "Fri 18 Dec". */
export function dayWord(date: string, today: string): string {
  if (date === today) return 'today';
  if (date === addDays(today, 1)) return 'tomorrow';
  for (let n = 2; n < 7; n++) if (date === addDays(today, n)) return weekdayOf(date);
  return periodLabel('day', date);
}

function changeLabel(change: TaskChange, today: string): string {
  switch (change.kind) {
    case 'reschedule':
      return `Move to ${dayWord(change.date, today)}`;
    case 'wont_do':
      return 'Mark Won\u2019t do';
    case 'move':
      return `Move to ${change.list}`;
    case 'add_step':
      return `Add a step: ${change.text}`;
  }
}

/** The words on a Proposal's button, after its star: "New Task: Book dentist · Fri". */
export function proposalLabel(proposal: Proposal, today: string): string {
  switch (proposal.kind) {
    case 'new_tasks': {
      const [first] = proposal.tasks;
      if (proposal.tasks.length > 1) return `Split into ${proposal.tasks.length} Tasks`;
      if (!first) return 'New Task';
      return first.due_date
        ? `New Task: ${first.title} \u00b7 ${dayWord(first.due_date, today)}`
        : `New Task: ${first.title}`;
    }
    case 'change_task':
      return changeLabel(proposal.change, today);
    case 'done':
      return 'Mark done';
    case 'journal_prompt':
      return `Write about: ${proposal.text}`;
  }
}

/** The kinds of item that hold a Task and so offer Done, Reschedule and Won't do. */
export const hasTask = (item: Pick<NextItem, 'kind' | 'source_module' | 'source_id'>): boolean =>
  (item.kind === 'slipping' || item.kind === 'due') &&
  item.source_module === 'todo' &&
  !!item.source_id;

/** What a kind offers besides Reply and Ask AI. */
export function fixedActions(
  item: Pick<NextItem, 'kind' | 'source_module' | 'source_id'>,
): ('make_task' | 'already_done' | 'done' | 'reschedule' | 'wont_do')[] {
  if (item.kind === 'intention') return ['make_task', 'already_done'];
  return hasTask(item) ? ['done', 'reschedule', 'wont_do'] : [];
}

const HANDLED_WORDS: Record<HandledAction, string> = {
  proposal: 'Applied',
  done: 'Done',
  reschedule: 'Rescheduled',
  wont_do: 'Won\u2019t do',
  make_task: 'Made a Task',
  already_done: 'Already done',
  reply: 'Replied',
  ask: 'Asked',
};

/** "Made a Task", "Replied", "Won't do": what the handled line starts with. */
export const handledWord = (action: HandledAction): string => HANDLED_WORDS[action];

/**
 * A day as it reads on a line kept for later ("Rescheduled to Fri"): the weekday within the coming
 * week (today and tomorrow are not named, they would be wrong tomorrow), else "Fri 18 Dec".
 */
export function shortDay(date: string, today: string): string {
  for (let n = 0; n < 7; n++) if (date === addDays(today, n)) return weekdayOf(date);
  return periodLabel('day', date);
}

const ISO_DAY = /^\d{4}-\d{2}-\d{2}$/;

/**
 * What applying a Proposal did, in the words the handled line keeps: the summary Rust gave plus
 * its detail ("Rescheduled" + a date is "Rescheduled to Fri", "Moved" + a List "Moved to Work").
 */
export function appliedPhrase(summary: string, detail: string | null, today: string): string {
  if (!detail) return summary;
  return `${summary} to ${ISO_DAY.test(detail) ? shortDay(detail, today) : detail}`;
}

/** Everything a handling points at: its list of targets, or the one older handlings have. */
export const handledTargets = (handled: Pick<Handled, 'target' | 'targets'>): HandledTarget[] =>
  handled.targets?.length ? handled.targets : handled.target ? [handled.target] : [];

/** What the handled line says: its own phrase ("Rescheduled to Fri", "Made 3 Tasks"), else the action's word. */
export const handledLine = (handled: Pick<Handled, 'action' | 'detail'>): string =>
  handled.detail?.trim() || HANDLED_WORDS[handled.action];

/** Whether a handling leaves something to open: the Task made, the Entry, the Conversation. */
export const handledOpens = (handled: Handled): boolean => handledTargets(handled).length > 0;

/** The link a handled line's Open follows, or null. */
export function handledLink(handled: Handled): string | null {
  const target = handledTargets(handled)[0];
  if (!target) return null;
  const id = encodeURIComponent(target.id);
  if (target.kind === 'task') return `mnemora://todo?task=${id}`;
  if (target.kind === 'conversation') return `mnemora://ai?conversation=${id}`;
  // A Reply is written on the Page of the day it was handled.
  if (target.kind === 'entry') return `mnemora://journal?date=${handled.on}&entry=${id}`;
  return null;
}

/** The newest change the AI or a Next action made to an item: what Undo puts back; null when later edits are all the person's. */
export function undoRecordOf(rows: readonly ActivityRowView[]): ActivityRowView['record'] | null {
  const row = rows.find((r) => r.undoable && (r.source === 'ai' || r.source === 'next'));
  return row ? row.record : null;
}

/** The origin a Next action is marked with in the change log. */
export const nextOrigin = (context: Pick<NextContext, 'kind' | 'start' | 'soFarAt'>): string =>
  context.soFarAt
    ? `sofar/${context.kind}/${context.start}@${context.soFarAt}`
    : `reflection/${context.kind}/${context.start}`;

/** The `source` a Todo command takes for a fixed action: "next", naming the Reflection. */
export const nextSource = (context: Pick<NextContext, 'kind' | 'start' | 'soFarAt'>): string =>
  `next:${nextOrigin(context)}`;

/** The link to a Reflection (`mnemora://ai?reflection=...`). */
export const reflectionLink = (context: Pick<NextContext, 'kind' | 'start'>): string =>
  `mnemora://ai?reflection=${encodeURIComponent(reflectionId(context.kind, context.start))}`;

const oneLine = (text: string) => text.replace(/\s+/g, ' ').trim();
const inLink = (text: string) => oneLine(text).replace(/([[\]\\])/g, '\\$1');

/** The Entry a Reply saves: a quote line of the item linked to its Reflection, a blank line, the reply. */
export function replyEntryText(
  line: string,
  context: Pick<NextContext, 'kind' | 'start'>,
  reply: string,
): string {
  const quote = `> [${inLink(line)} \u2014 Next, ${periodLabel(context.kind, context.start)}](${reflectionLink(context)})`;
  return `${quote}\n\n${reply.trim()}`;
}

/** The chip's words: "From Next · Tue 16 Dec". */
export const fromNextLabel = (context: Pick<NextContext, 'kind' | 'start'>): string =>
  `From Next \u00b7 ${periodLabel(context.kind, context.start)}`;

/**
 * The first question of "Ask AI": the item and where it came from, the Source id so the AI can read
 * it, and as its last line a Markdown link `[From Next · Tue 16 Dec](mnemora://ai?reflection=...)`
 * that the Conversation view shows as a chip (see `splitFromNext`).
 */
export function askQuestion(
  item: Pick<NextItem, 'line' | 'source_module' | 'source_id'>,
  context: Pick<NextContext, 'kind' | 'start'>,
): string {
  const lines = [
    `Help me with: ${oneLine(item.line)} \u2014 from your Reflection of ${periodLabel(context.kind, context.start)}`,
  ];
  if (item.source_id) {
    lines.push(`Source: ${item.source_module === 'todo' ? 'Task' : 'Entry'} ${item.source_id}`);
  }
  lines.push('', `[${fromNextLabel(context)}](${reflectionLink(context)})`);
  return lines.join('\n');
}

const CHIP = /\n\n\[(From Next \u00b7 [^\]]+)\]\((mnemora:\/\/ai\?reflection=[^)\s]+)\)$/;

/** Takes the "From Next" chip off a question's text: the text to show, and the chip when it has one. */
export function splitFromNext(text: string): {
  text: string;
  chip: { label: string; link: string } | null;
} {
  const match = CHIP.exec(text);
  if (!match) return { text, chip: null };
  return {
    text: text.slice(0, match.index),
    chip: { label: match[1] ?? '', link: match[2] ?? '' },
  };
}

/** The Proposal button of an item: only while it is not handled. */
export const proposalOf = (item: NextItem): Proposal | null =>
  item.handled ? null : (item.proposal ?? null);
