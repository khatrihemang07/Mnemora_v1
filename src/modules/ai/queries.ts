import { infiniteQueryOptions, queryOptions } from '@tanstack/svelte-query';
import { commands, type LocalContext, type ReflectionKind } from '../../lib/ipc/bindings';
import { unwrap } from '../../lib/ipc/unwrap';

/** Every AI query starts with `ai`, so a change can refresh them all at once. */
/** Conversations per history page. */
export const HISTORY_PAGE = 30;

export const aiKeys = {
  all: ['ai'] as const,
  /** Every history query (any search), refreshed together. */
  history: ['ai', 'conversations'] as const,
  saved: ['ai', 'saved'] as const,
  conversation: (id: string) => ['ai', 'conversation', id] as const,
  providers: ['ai', 'providers'] as const,
  usage: ['ai', 'usage'] as const,
  models: (providerId: string) => ['ai', 'models', providerId] as const,
  /** Every Reflection query (one period, dates, Backlog, Next, status, settings), refreshed together. */
  reflections: ['ai', 'reflections'] as const,
  reflection: (kind: ReflectionKind, start: string) =>
    ['ai', 'reflections', 'one', kind, start] as const,
  dates: (from: string, to: string, today: string) =>
    ['ai', 'reflections', 'dates', from, to, today] as const,
  stale: (kind: ReflectionKind, start: string) =>
    ['ai', 'reflections', 'stale', kind, start] as const,
  backlog: ['ai', 'reflections', 'backlog'] as const,
  finished: (kind: ReflectionKind, start: string, today: string) =>
    ['ai', 'reflections', 'finished', kind, start, today] as const,
  next: (today: string) => ['ai', 'reflections', 'next', today] as const,
  reflectionStatus: ['ai', 'reflections', 'status'] as const,
  reflectionSettings: ['ai', 'reflections', 'settings'] as const,
};

/** A Conversation with its entries. Refreshed when a Run saves an entry or ends. */
export function conversationOptions(id: string) {
  return queryOptions({
    queryKey: aiKeys.conversation(id),
    queryFn: () => unwrap(commands.aiConversationGet(id)),
  });
}

/** This device's Providers. Never carries a key. */
export const providersOptions = queryOptions({
  queryKey: aiKeys.providers,
  queryFn: () => unwrap(commands.aiProviderList()),
});

/** The Models this device has used, most recent and most used. */
export const usageOptions = queryOptions({
  queryKey: aiKeys.usage,
  queryFn: () => unwrap(commands.aiModelsUsage()),
});

/** A Provider's Model ids, and which of them are paid routes (OpenRouter only). */
export interface ProviderModels {
  models: string[];
  paid: string[];
}

/**
 * The full Model list of one Provider. Fetched only when the person browses or searches, then kept
 * for the session: the cache never goes stale and is not dropped while the app runs.
 */
export function modelsOptions(providerId: string) {
  return queryOptions({
    queryKey: aiKeys.models(providerId),
    queryFn: async (): Promise<ProviderModels> => {
      const list = await unwrap(commands.aiModelsSearch(providerId, ''));
      if (list.failure) throw new Error(list.message);
      return { models: list.models, paid: list.paid_models };
    },
    staleTime: Number.POSITIVE_INFINITY,
    gcTime: Number.POSITIVE_INFINITY,
    retry: false,
  });
}

/** The history, a page at a time, newest first, filtered by title. */
export function historyOptions(query: string) {
  return infiniteQueryOptions({
    queryKey: [...aiKeys.history, query] as const,
    queryFn: ({ pageParam }) => unwrap(commands.aiConversationList(query, pageParam, HISTORY_PAGE)),
    initialPageParam: 0,
    getNextPageParam: (last, pages) =>
      last.more ? pages.reduce((total, page) => total + page.items.length, 0) : undefined,
  });
}

/** The Saved questions in their order. */
export const savedOptions = queryOptions({
  queryKey: aiKeys.saved,
  queryFn: () => unwrap(commands.aiSavedList()),
});

/** The Reflection of one period, or none when it is not made. */
export function reflectionOptions(kind: ReflectionKind, start: string) {
  return queryOptions({
    queryKey: aiKeys.reflection(kind, start),
    queryFn: () => unwrap(commands.aiReflectionGet(kind, start)),
  });
}

/** Whether a period is over, by the backend's one rule (a Day ends at 01:00 the next morning). */
export function finishedOptions(kind: ReflectionKind, start: string, local: LocalContext) {
  return queryOptions({
    queryKey: aiKeys.finished(kind, start, local.today),
    queryFn: () => unwrap(commands.aiReflectionFinished(kind, start, local)),
  });
}

/** Which periods in a span have records and which have a Reflection (the picker's marks), and the earliest record. */
export function datesOptions(from: string, to: string, local: LocalContext) {
  return queryOptions({
    queryKey: aiKeys.dates(from, to, local.today),
    queryFn: () => unwrap(commands.aiReflectionDates(from, to, local)),
  });
}

/** Whether the records of a kept Reflection changed after it was made. */
export function staleOptions(kind: ReflectionKind, start: string, local: LocalContext) {
  return queryOptions({
    queryKey: aiKeys.stale(kind, start),
    queryFn: () => unwrap(commands.aiReflectionIsStale(kind, start, local)),
  });
}

/** The Backlog on this device. */
export const backlogOptions = queryOptions({
  queryKey: aiKeys.backlog,
  queryFn: () => unwrap(commands.aiReflectionBacklogList()),
});

/** Yesterday's Next (or the previous one), minus what was dismissed. */
export function nextOptions(today: string) {
  return queryOptions({
    queryKey: aiKeys.next(today),
    queryFn: () => unwrap(commands.aiReflectionNext(today)),
  });
}

/** What the Reflections loop is doing. The Reflections event keeps it current. */
export const reflectionStatusOptions = queryOptions({
  queryKey: aiKeys.reflectionStatus,
  queryFn: () => unwrap(commands.aiReflectionsStatus()),
});

/** The Reflections switch, Provider and Model. */
export const reflectionSettingsOptions = queryOptions({
  queryKey: aiKeys.reflectionSettings,
  queryFn: () => unwrap(commands.aiReflectionsSettingsGet()),
});
