import {
  commands,
  type LocalContext,
  type PeriodRef,
  type ReflectionKind,
} from '../../lib/ipc/bindings';
import { queryClient } from '../../lib/ipc/query-client';
import { unwrap } from '../../lib/ipc/unwrap';
import { notifyError } from '../../lib/ui/toast';
import { aiKeys } from './queries';

/**
 * Runs a Backlog command and keeps what shows it current: the list takes the answer, the status
 * (whose line counts the Backlog) is fetched again. A failure is a toast; nothing else changes.
 */
async function run(
  command: () => ReturnType<typeof commands.aiReflectionBacklogClear>,
  failure: string,
): Promise<boolean> {
  try {
    queryClient.setQueryData(aiKeys.backlog, await unwrap(command()));
    void queryClient.invalidateQueries({ queryKey: aiKeys.reflectionStatus });
    return true;
  } catch (error) {
    notifyError(error instanceof Error ? error.message : failure);
    return false;
  }
}

/** Queues periods to be made in the background. */
export const addToBacklog = (periods: PeriodRef[], local: LocalContext) =>
  run(() => commands.aiReflectionBacklogAdd(periods, local), 'Could not add to the Backlog.');

export const removeFromBacklog = (kind: ReflectionKind, start: string) =>
  run(() => commands.aiReflectionBacklogRemove(kind, start), 'Could not remove that.');

export const clearBacklog = () =>
  run(() => commands.aiReflectionBacklogClear(), 'Could not clear the Backlog.');

export const pauseBacklog = () =>
  run(() => commands.aiReflectionBacklogPause(), 'Could not pause the Backlog.');

/** Also "Try again" after a stop. */
export const resumeBacklog = () =>
  run(() => commands.aiReflectionBacklogResume(), 'Could not resume the Backlog.');
