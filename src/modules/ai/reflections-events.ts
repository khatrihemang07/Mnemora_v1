import type { QueryClient } from '@tanstack/svelte-query';
import type { AiReflectionsEvent } from '../../lib/ipc/bindings';
import { aiKeys } from './queries';

/**
 * Refetches every Reflection query except the status. The status is kept current by the
 * Reflections event alone (every command that changes it announces): fetching it again would race
 * the events, and an answer read earlier would overwrite a newer one.
 */
export function refreshReflections(client: QueryClient): Promise<void> {
  return client.invalidateQueries({
    queryKey: aiKeys.reflections,
    predicate: (query) => query.queryKey[2] !== aiKeys.reflectionStatus[2],
  });
}

/** Takes one Reflections event in: the status as the event says, and what a made Reflection changed. */
export function applyReflectionsEvent(client: QueryClient, event: AiReflectionsEvent): void {
  client.setQueryData(aiKeys.reflectionStatus, event.status);
  // A made Reflection changes periods, marks and Next; any event may change the Backlog's rows.
  if (event.made !== null) void refreshReflections(client);
  else void client.invalidateQueries({ queryKey: aiKeys.backlog });
}
