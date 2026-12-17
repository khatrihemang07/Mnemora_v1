import {
  commands,
  type Handled,
  type HandledAction,
  type HandledTarget,
  type LocalContext,
  type LocalNow,
  type NextItem,
  type RecordRef,
  type ReflectionKind,
} from '../../lib/ipc/bindings';
import { queryClient } from '../../lib/ipc/query-client';
import { unwrap } from '../../lib/ipc/unwrap';
import { quickAddRequests } from '../../lib/quick-add-request.svelte';
import { notifyAction, notifyError, notifyUndo } from '../../lib/ui/toast';
import { routeForLink } from '../../shell/deep-links';
import { moduleContext } from '../../shell/module-context';
import { modules } from '../../shell/registry';
import { aiRequests } from './ai-requests.svelte';
import {
  appliedPhrase,
  askQuestion,
  handledLink,
  handledTargets,
  type NextContext,
  nextSource,
  replyEntryText,
  shortDay,
  undoRecordOf,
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
      void unwrap(commands.aiNextUndismiss(key, true)).then(refresh);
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

const pad = (n: number) => String(n).padStart(2, '0');

/** The device's today and now, as the Todo commands take them. */
function localNow(): LocalNow {
  const d = new Date();
  return {
    today: `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`,
    now: `${pad(d.getHours())}:${pad(d.getMinutes())}`,
    offset_min: -d.getTimezoneOffset(),
  };
}

/** What Todo and the Journal show is read again after an action wrote there. */
function refreshWritten(): void {
  void queryClient.invalidateQueries({ queryKey: ['todo'] });
  void queryClient.invalidateQueries({ queryKey: ['journal'] });
}

const failure = (error: unknown, fallback: string) =>
  notifyError(error instanceof Error ? error.message : fallback);

/** Marks the item handled: at once on screen, kept in the store, and read back for a kept Reflection. */
async function mark(
  item: NextItem,
  context: NextContext,
  action: HandledAction,
  targets: HandledTarget[],
  detail: string | null = null,
): Promise<void> {
  const key = item.key;
  if (!key) return;
  handledOverlay.set(key, {
    action,
    target: targets[0] ?? null,
    targets,
    detail,
    on: context.today,
  });
  await unwrap(commands.aiNextHandle(key, context.today, action, targets, detail));
  if (context.soFarAt === null) {
    await refreshReflections(queryClient);
    handledOverlay.forget(key);
  }
}

/** Takes the handling back: the item shows as it was. */
async function unmark(item: NextItem, context: NextContext): Promise<void> {
  const key = item.key;
  if (!key) return;
  handledOverlay.set(key, null);
  await unwrap(commands.aiNextUnhandle(key));
  if (context.soFarAt === null) {
    await refreshReflections(queryClient);
    handledOverlay.forget(key);
  }
}

const taskTarget = (id: string): HandledTarget => ({ kind: 'task', id });

/** The change of a Task that the AI or a Next action made last: what Undo would put back. */
async function madeRecord(entity: 'task', id: string): Promise<RecordRef | null> {
  const zone = Intl.DateTimeFormat().resolvedOptions().timeZone;
  const timeline = await unwrap(
    commands.activityItem({ module: 'todo', entity, id }, null, 20, zone),
  );
  return undoRecordOf(timeline.days.flatMap((day) => day.rows));
}

/** Puts back what an action made of `ids` (newest change by the AI or Next each). */
async function undoTasks(ids: readonly string[]): Promise<void> {
  for (const id of ids) {
    const record = await madeRecord('task', id);
    if (record) await unwrap(commands.activityUndo(record));
  }
  refreshWritten();
}

/** Undo for a handled line: reverses the change it made (when there was one), then takes the handling back. */
export async function undoHandled(
  item: NextItem,
  context: NextContext,
  handled: Handled,
): Promise<void> {
  try {
    const targets = handledTargets(handled);
    const tasks = targets.filter((t) => t.kind === 'task').map((t) => t.id);
    if (tasks.length > 0 && handled.action !== 'ask') {
      await undoTasks(tasks);
    } else {
      const entry = targets.find((t) => t.kind === 'entry');
      if (entry) {
        await unwrap(commands.journalEntryDelete(entry.id));
        refreshWritten();
      }
    }
    await unmark(item, context);
  } catch (error) {
    failure(error, 'Could not undo that.');
  }
}

/** Opens what a handled item points at (the Task made, the Entry, the Conversation). */
export function openHandled(handled: Handled): void {
  const link = handledLink(handled);
  if (link) moduleContext.navigate(routeForLink(link, modules));
}

/** Runs one action: its failure is a toast; on success the item is handled and a toast offers Undo. */
async function act(
  item: NextItem,
  context: NextContext,
  action: HandledAction,
  message: string,
  work: () => Promise<{ targets: HandledTarget[]; message?: string; detail?: string | null }>,
): Promise<boolean> {
  try {
    const { targets, message: said = message, detail = null } = await work();
    await mark(item, context, action, targets, detail);
    refreshWritten();
    const handled: Handled = {
      action,
      target: targets[0] ?? null,
      targets,
      detail,
      on: context.today,
    };
    notifyUndo(said, () => void undoHandled(item, context, handled));
    return true;
  } catch (error) {
    failure(error, 'Could not do that.');
    return false;
  }
}

/** Applies the Proposal because it was tapped. A journal prompt is not applied: the caller opens Reply. */
export function applyProposal(item: NextItem, context: NextContext): Promise<boolean> {
  const key = item.key;
  if (!key) return Promise.resolve(false);
  return act(item, context, 'proposal', 'Done', async () => {
    const applied = await unwrap(
      commands.aiNextApply(
        key,
        {
          kind: context.kind,
          start_date: context.start,
          so_far_at: context.soFarAt,
          proposal: context.soFarAt === null ? null : (item.proposal ?? null),
        },
        localNow(),
      ),
    );
    // What the handled line says, kept with the handling: "Rescheduled to Fri", "Made 3 Tasks".
    return {
      targets: applied.task_ids.map(taskTarget),
      message: applied.summary,
      detail: appliedPhrase(applied.summary, applied.detail, context.today),
    };
  });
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
    onadded: (task) =>
      void act(item, context, 'make_task', 'Made a Task', () =>
        Promise.resolve({ targets: [taskTarget(task.id)] }),
      ),
  });
}

/** A Task titled `title` in the Inbox, marked as from Next, for when Quick add is not there. */
export function makeTaskFromTitle(
  item: NextItem,
  context: NextContext,
  title: string,
): Promise<boolean> {
  return act(item, context, 'make_task', 'Made a Task', async () => {
    const task = await unwrap(
      commands.todoTaskCreate(
        title,
        null,
        null,
        { notes: '', priority: null, repeat: null, understood: null },
        nextSource(context),
      ),
    );
    return { targets: [taskTarget(task.id)] };
  });
}

/** "Already done": nothing is written, the item is only handled. */
export function alreadyDone(item: NextItem, context: NextContext): Promise<boolean> {
  return act(item, context, 'already_done', 'Marked as already done', () =>
    Promise.resolve({ targets: [] }),
  );
}

/** Done, Won't do or Reschedule on the item's Task. */
export function changeTask(
  item: NextItem,
  context: NextContext,
  change: { kind: 'done' } | { kind: 'wont_do' } | { kind: 'reschedule'; date: string },
): Promise<boolean> {
  const id = item.source_id;
  if (!id) return Promise.resolve(false);
  const source = nextSource(context);
  const now = localNow();
  if (change.kind === 'done') {
    return act(item, context, 'done', 'Done', async () => {
      await unwrap(commands.todoTaskComplete(id, now, source));
      return { targets: [taskTarget(id)] };
    });
  }
  if (change.kind === 'wont_do') {
    return act(item, context, 'wont_do', 'Marked Won\u2019t do', async () => {
      await unwrap(commands.todoTaskWontDo(id, now, source));
      return { targets: [taskTarget(id)] };
    });
  }
  const date = change.date;
  return act(item, context, 'reschedule', 'Rescheduled', async () => {
    await unwrap(commands.todoTaskSetWhen(id, date, null, null, now, source));
    return { targets: [taskTarget(id)], detail: `Rescheduled to ${shortDay(date, context.today)}` };
  });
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
      commands.journalEntryCreate({
        page_date: now.today,
        text: replyEntryText(item.line, context, reply),
        written_tz: Intl.DateTimeFormat().resolvedOptions().timeZone,
        written_offset_min: now.offset_min,
        session_id: crypto.randomUUID(),
      }),
    );
    await mark(item, { ...context, today: now.today }, 'reply', [{ kind: 'entry', id: entry.id }]);
    refreshWritten();
    notifyAction('Saved to today', 'Open', () =>
      moduleContext.navigate(
        routeForLink(
          `mnemora://journal?date=${now.today}&entry=${encodeURIComponent(entry.id)}`,
          modules,
        ),
      ),
    );
    return true;
  } catch (error) {
    failure(error, 'Could not save your reply.');
    return false;
  }
}

/** Ask AI: a new Conversation whose first question is built from the item, sent at once. */
export function askAI(item: NextItem, context: NextContext): void {
  aiRequests.askAndSend(askQuestion(item, context), (conversationId) => {
    void mark(item, context, 'ask', [{ kind: 'conversation', id: conversationId }]).catch((error) =>
      failure(error, 'Could not mark that as asked.'),
    );
  });
  moduleContext.navigate('/ai');
}
