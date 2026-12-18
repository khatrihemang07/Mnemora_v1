import { tick } from 'svelte';
import { useInstead } from '../../lib/activity/undo-actions.svelte';
import {
  type Acted,
  commands,
  type Handled,
  type LocalContext,
  type NextAct,
  type NextItem,
  type ReflectionKind,
  type UndoResult,
} from '../../lib/ipc/bindings';
import { queryClient } from '../../lib/ipc/query-client';
import { unwrap } from '../../lib/ipc/unwrap';
import { quickAddRequests } from '../../lib/quick-add-request.svelte';
import { localNow } from '../../lib/time/local';
import { notifyAction, notifyError, notifyUndo } from '../../lib/ui/toast';
import { routeForLink } from '../../shell/deep-links';
import { moduleContext } from '../../shell/module-context';
import { modules } from '../../shell/registry';
import { aiRequests } from './ai-requests.svelte';
import { focusNextRow } from './focus';
import {
  askQuestion,
  handledLink,
  type NextContext,
  nextRefOf,
  nextSource,
  replyEntryText,
} from './next-handled';
import { nextLink } from './next-items';
import { handledOverlay } from './next-overlay.svelte';
import { aiKeys, reflectionOptions } from './queries';
import { entryDateOf } from './reflection-text';
import { refreshReflections } from './reflections-events';

/**
 * Opens what a Next item is about. An Entry's Page comes from the Sources of the Reflection the item
 * is in (read once and kept); an Entry not among them opens the Journal.
 */
export async function openNextItem(
  item: NextItem,
  from: { kind: ReflectionKind; start: string },
): Promise<void> {
  let date: string | null = null;
  if (item.source_module === 'journal') {
    try {
      const reflection = await queryClient.ensureQueryData(
        reflectionOptions(from.kind, from.start),
      );
      date = reflection ? entryDateOf(item, reflection.sources) : null;
    } catch {
      date = null;
    }
  }
  const link = nextLink(item, date);
  if (link) moduleContext.navigate(routeForLink(link, modules));
}

/** Dismisses a Next item at once and offers Undo, merging several dismissals into one toast. */
export async function dismissNextItem(item: NextItem, today: string): Promise<void> {
  const key = item.key;
  if (!key) return;
  const refresh = () => refreshReflections(queryClient);
  try {
    await unwrap(commands.aiNextDismiss(key, today));
  } catch (failure) {
    notifyError(failure instanceof Error ? failure.message : 'Could not dismiss that.');
    return;
  }
  void refresh();
  notifyUndo(
    'Dismissed from Next',
    () => {
      // The row comes back where it was; focus goes to it rather than staying on the closing toast.
      void unwrap(commands.aiNextUndismiss(key, true))
        .then(refresh)
        .then(tick)
        .then(() => focusNextRow(key));
    },
    { group: 'next-dismiss', many: (n) => `${n} dismissed from Next` },
  );
}

/** "Try now": makes what is due at once, and refreshes the status and the lists. */
export async function tryReflectionsNow(context: LocalContext): Promise<void> {
  try {
    const result = await unwrap(commands.aiReflectionsTryNow(context));
    queryClient.setQueryData(aiKeys.reflectionStatus, result);
    void refreshReflections(queryClient);
  } catch (failure) {
    notifyError(failure instanceof Error ? failure.message : 'Could not try now.');
  }
}

// ---- Acting on a Next item -------------------------------------------------------------------

/** What Todo and the Journal show is read again after an action wrote there. */
function refreshWritten(): void {
  void queryClient.invalidateQueries({ queryKey: ['todo'] });
  void queryClient.invalidateQueries({ queryKey: ['journal'] });
  void queryClient.invalidateQueries({ queryKey: ['activity'] });
}

const failure = (error: unknown, fallback: string) =>
  notifyError(error instanceof Error ? error.message : fallback);

/**
 * Shows an item's handling: at once on screen (a So far is not kept, so the screen holds it), and
 * read back for a kept Reflection. `null` shows the item as it was.
 */
async function markHandled(
  item: NextItem,
  context: NextContext,
  handled: Handled | null,
): Promise<void> {
  const key = item.key;
  if (!key) return;
  handledOverlay.set(key, handled);
  if (context.soFarAt === null) {
    await refreshReflections(queryClient);
    handledOverlay.forget(key);
  }
}

/** Shows the item as it was again after Undo. */
const unmarkHandled = (item: NextItem, context: NextContext): Promise<void> =>
  markHandled(item, context, null);

/** What Undo of a handling replaced of later changes, as one toast with one button to keep them. */
function reportClashes(results: readonly UndoResult[]): void {
  const clashes = results.flatMap((r) => r.clashes.map((clash) => ({ clash, undo: r.new_record })));
  if (clashes.length === 0) return;
  const kept = [...new Set(clashes.map((c) => c.undo))];
  notifyAction('Undone, but your later changes were replaced', 'Use mine instead', () => {
    for (const undo of kept) {
      const fields = clashes.filter((c) => c.undo === undo).map((c) => c.clash.field);
      void useInstead(undo, fields, 'your later changes');
    }
  });
}

/** Undo for a handled line: Rust puts back what the action made and shows the item again, in one go. */
export async function undoHandled(item: NextItem, context: NextContext): Promise<void> {
  const key = item.key;
  if (!key) return;
  try {
    const results = await unwrap(commands.aiNextUndo(key));
    refreshWritten();
    await unmarkHandled(item, context);
    reportClashes(results);
  } catch (error) {
    failure(error, 'Could not undo that.');
  }
}

/** Opens what a handled item points at (the Task made, the Entry, the Conversation). */
export function openHandled(handled: Handled): void {
  const link = handledLink(handled);
  if (link) moduleContext.navigate(routeForLink(link, modules));
}

/**
 * Runs one action: Rust makes the change and marks the item handled in one transaction. Its failure
 * is a toast; on success the item shows handled and, unless `toast` says otherwise, a toast offers
 * Undo. Returns what was done, or null.
 */
async function runNextAction(
  item: NextItem,
  context: NextContext,
  act: NextAct,
  toast: ((acted: Acted) => void) | null = (acted) =>
    notifyUndo(acted.summary, () => void undoHandled(item, context)),
): Promise<Acted | null> {
  const key = item.key;
  if (!key) return null;
  try {
    const acted = await unwrap(commands.aiNextAct(key, nextRefOf(item, context), act, localNow()));
    await markHandled(item, context, acted.handled);
    refreshWritten();
    toast?.(acted);
    return acted;
  } catch (error) {
    failure(error, 'Could not do that.');
    return null;
  }
}

/** Applies the Proposal because it was tapped. A journal prompt is not applied: the caller opens Reply. */
export async function applyProposal(item: NextItem, context: NextContext): Promise<boolean> {
  return (await runNextAction(item, context, { kind: 'proposal' })) !== null;
}

/**
 * "Make it a Task": opens the real Quick add box with the item's line in it; the Task it adds is
 * marked as from Next, and the item is handled with the new Task's id. False when there is no box
 * (Todo is off): the caller then asks for the title in its own small box (`makeTaskFromTitle`).
 */
export function makeTask(item: NextItem, context: NextContext): boolean {
  return quickAddRequests.open({
    text: item.line,
    source: nextSource(context),
    onadded: (task) => void runNextAction(item, context, { kind: 'make_task', task_id: task.id }),
  });
}

/** A Task titled `title` in the Inbox, marked as from Next, for when Quick add is not there. */
export async function makeTaskFromTitle(
  item: NextItem,
  context: NextContext,
  title: string,
): Promise<boolean> {
  try {
    const task = await unwrap(
      commands.todoTaskCreate(
        title,
        null,
        null,
        { notes: '', priority: null, repeat: null, understood: null },
        nextSource(context),
      ),
    );
    return (await runNextAction(item, context, { kind: 'make_task', task_id: task.id })) !== null;
  } catch (error) {
    failure(error, 'Could not do that.');
    return false;
  }
}

/** "Already done": nothing is written, the item is only handled. */
export async function alreadyDone(item: NextItem, context: NextContext): Promise<boolean> {
  return (await runNextAction(item, context, { kind: 'already_done' })) !== null;
}

/** Done, Won't do or Reschedule on the item's Task. */
export async function changeTask(
  item: NextItem,
  context: NextContext,
  change: { kind: 'done' } | { kind: 'wont_do' } | { kind: 'reschedule'; date: string },
): Promise<boolean> {
  const task_id = item.source_id;
  if (!task_id) return false;
  const act: NextAct =
    change.kind === 'reschedule'
      ? { kind: 'reschedule', task_id, date: change.date }
      : { kind: change.kind, task_id };
  return (await runNextAction(item, context, act)) !== null;
}

/** Reply: a Journal Entry on today's Page quoting the item, linked to its Reflection. */
export async function saveReply(
  item: NextItem,
  context: NextContext,
  reply: string,
): Promise<boolean> {
  try {
    const now = localNow();
    const entry = await unwrap(
      commands.journalEntryCreate(
        {
          page_date: now.today,
          text: replyEntryText(item.line, context, reply),
          written_tz: Intl.DateTimeFormat().resolvedOptions().timeZone,
          written_offset_min: now.offset_min,
          session_id: crypto.randomUUID(),
        },
        nextSource(context),
      ),
    );
    // The Reply is handled on the Page of the day it was written.
    const acted = await runNextAction(
      item,
      { ...context, today: now.today },
      { kind: 'reply', entry_id: entry.id },
      // The toast offers Undo like every other action; Open is on the handled line.
    );
    return acted !== null;
  } catch (error) {
    failure(error, 'Could not save your reply.');
    return false;
  }
}

/** The Source an item is about, from the Sources the screen holds or the kept Reflection read. */
async function sourceOf(item: NextItem, context: NextContext) {
  if (!item.source_id) return null;
  const known = context.sources?.find((s) => s.id === item.source_id);
  if (known) return known;
  if (context.soFarAt !== null) return null;
  try {
    const reflection = await queryClient.ensureQueryData(
      reflectionOptions(context.kind, context.start),
    );
    return reflection?.sources.find((s) => s.id === item.source_id) ?? null;
  } catch {
    return null;
  }
}

/** Ask AI: a new Conversation whose first question is built from the item, sent at once. */
export async function askAI(item: NextItem, context: NextContext): Promise<void> {
  const source = await sourceOf(item, context);
  aiRequests.askAndSend(askQuestion(item, context, source), (conversationId) => {
    void runNextAction(item, context, { kind: 'ask', conversation_id: conversationId }, null);
  });
  moduleContext.navigate('/ai');
}
