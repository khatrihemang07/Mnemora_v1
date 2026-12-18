import type {
  Handled,
  HandledAction,
  HandledTarget,
  NextItem,
  NextRef,
  Origin,
  Proposal,
  ReflectionKind,
  Source,
  TaskChange,
} from '../../lib/ipc/bindings';
import { formatOrigin, reflectionOrigin, soFarOrigin } from '../../lib/origin';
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
  /** What the Reflection read, when the screen holds it: Ask AI names an item's Source from it. */
  sources?: readonly Source[];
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

/** One thing a Next row can do, by id. */
export type NextAction =
  | 'open'
  | 'reply'
  | 'make_task'
  | 'already_done'
  | 'done'
  | 'reschedule'
  | 'wont_do'
  | 'ask'
  | 'dismiss';

/**
 * The always-visible actions under an unhandled item, in order: Reply, Ask AI (the two with words),
 * then the kind's own (icons only) and Dismiss. A "Write about" Proposal already opens Reply pre-filled, so it stands in for Reply.
 */
export function rowActions(
  item: Pick<NextItem, 'kind' | 'source_module' | 'source_id' | 'proposal'>,
  { canDismiss }: { canDismiss: boolean },
): NextAction[] {
  return [
    ...(item.proposal?.kind === 'journal_prompt' ? [] : (['reply'] as const)),
    'ask',
    ...fixedActions(item),
    ...(canDismiss ? (['dismiss'] as const) : []),
  ];
}

/** The right-click and long-press menu: Open first (when it opens something), the kind's own, Reply, Ask AI, Dismiss. */
export function menuActions(
  item: Pick<NextItem, 'kind' | 'source_module' | 'source_id'>,
  { canDismiss, hasOpen }: { canDismiss: boolean; hasOpen: boolean },
): NextAction[] {
  return [
    ...(hasOpen ? (['open'] as const) : []),
    ...fixedActions(item),
    'reply',
    'ask',
    ...(canDismiss ? (['dismiss'] as const) : []),
  ];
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

/** Which glyph leads a handled line: the same icon as the action's button. */
export type HandledGlyph = 'check' | 'circle_slash' | 'calendar_clock';

const HANDLED_GLYPHS: Record<HandledAction, HandledGlyph> = {
  proposal: 'check',
  done: 'check',
  reschedule: 'calendar_clock',
  wont_do: 'circle_slash',
  make_task: 'check',
  already_done: 'check',
  reply: 'check',
  ask: 'check',
};

/** The glyph before a handled line: Check, but CircleSlash for Won't do and CalendarClock for Rescheduled. */
export const handledGlyph = (action: HandledAction): HandledGlyph => HANDLED_GLYPHS[action];

/** "Made a Task", "Replied", "Won't do": what the handled line starts with. */
export const handledWord = (action: HandledAction): string => HANDLED_WORDS[action];

/** Everything a handling points at (what Open follows is the first). */
export const handledTargets = (handled: Pick<Handled, 'targets'>): HandledTarget[] =>
  handled.targets ?? [];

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

/** Where an item is: its Reflection, or the So far with the time it was written as of. */
export const originOf = (context: Pick<NextContext, 'kind' | 'start' | 'soFarAt'>): Origin =>
  context.soFarAt
    ? soFarOrigin(context.kind, context.start, context.soFarAt)
    : reflectionOrigin(context.kind, context.start);

/** What `ai_next_act` is sent for an item: where it is and, for a So far (not kept), its Proposal. */
export const nextRefOf = (
  item: Pick<NextItem, 'proposal'>,
  context: Pick<NextContext, 'kind' | 'start' | 'soFarAt'>,
): NextRef => ({
  origin: originOf(context),
  proposal: context.soFarAt === null ? null : (item.proposal ?? null),
});

/** The `source` a Todo command takes for a fixed action: "next", naming the Reflection. */
export const nextSource = (context: Pick<NextContext, 'kind' | 'start' | 'soFarAt'>): string =>
  `next:${formatOrigin(originOf(context))}`;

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
 * The first question of "Ask AI": it asks to talk the item over, not to change anything (the AI
 * suggests and the person says "do it"). It names the item and where it came from, the Source's
 * title and day when known, and the Source id so the AI can read it. Its last line is a Markdown
 * link `[From Next · Tue 16 Dec](mnemora://ai?reflection=...)` that the Conversation view shows as
 * a chip (see `splitFromNext`).
 */
export function askQuestion(
  item: Pick<NextItem, 'line' | 'source_module' | 'source_id'>,
  context: Pick<NextContext, 'kind' | 'start'>,
  source?: Pick<Source, 'title' | 'date'> | null,
): string {
  const lines = [
    `Tell me more about this and what I could do: ${oneLine(item.line)}`,
    `It is from your Reflection of ${periodLabel(context.kind, context.start)}.`,
  ];
  if (item.source_id) {
    const what = item.source_module === 'todo' ? 'Task' : 'Entry';
    const title = source?.title ? ` \u201c${oneLine(source.title)}\u201d` : '';
    const day = source?.date ? ` (${periodLabel('day', source.date)})` : '';
    lines.push(`Source: ${what} ${item.source_id}${title}${day}`);
  }
  lines.push('', `[${fromNextLabel(context)}](${reflectionLink(context)})`);
  return lines.join('\n');
}

const CHIP = /\n\n\[(From Next \u00b7 [^\]]+)\]\((mnemora:\/\/ai\?reflection=[^)\s]+)\)$/;

/** The Source line of the question keeps its id for the AI; the person reads the title and day only. */
const hideSourceId = (text: string): string =>
  text.replace(/^(Source: (?:Task|Entry)) [^\s\u201c(]+/m, '$1');

/** Takes the "From Next" chip off a question's text: the text to show, and the chip when it has one. */
export function splitFromNext(text: string): {
  text: string;
  chip: { label: string; link: string } | null;
} {
  const match = CHIP.exec(text);
  if (!match) return { text, chip: null };
  return {
    text: hideSourceId(text.slice(0, match.index)),
    chip: { label: match[1] ?? '', link: match[2] ?? '' },
  };
}

/**
 * Whether dismissing `item` today hides it in the Reflection that ends on `end` (Rust's `hides`): a
 * Slipping or Due item is only put aside for the Next of a later day, so in a Reflection that has
 * not ended before today a dismissal would change nothing there and is not offered.
 */
export const dismissHidesHere = (
  item: Pick<NextItem, 'kind'>,
  end: string,
  today: string,
): boolean => (item.kind === 'slipping' || item.kind === 'due' ? today > end : true);

/** The Proposal button of an item: only while it is not handled. */
export const proposalOf = (item: NextItem): Proposal | null =>
  item.handled ? null : (item.proposal ?? null);
