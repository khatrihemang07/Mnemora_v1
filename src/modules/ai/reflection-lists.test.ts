import { type InfiniteData, InfiniteQueryObserver, QueryClient } from '@tanstack/svelte-query';
import { describe, expect, it } from 'vitest';
import { listsSettled } from './reflection-lists';

const KINDS = ['day', 'week', 'month'] as const;
type Page = (typeof KINDS)[number][];
type Observer = InfiniteQueryObserver<Page, Error, InfiniteData<Page>, string[], number>;
type Snapshot = ReturnType<Observer['trackResult']>;

/**
 * A page that reads three list queries as `createInfiniteQuery` lets it: a result is replaced only
 * when a field the page has already read has changed, and the page draws again once the batch of
 * notifications is through.
 */
function openLists() {
  const client = new QueryClient({
    defaultOptions: { queries: { retry: false, networkMode: 'always' } },
  });
  const latest = {} as Record<(typeof KINDS)[number], Snapshot>;
  let settled = false;
  const draw = () => {
    // The page reads every list's error first, then asks whether the lists are settled.
    for (const kind of KINDS) void latest[kind].isError;
    settled = listsSettled(KINDS.map((kind) => latest[kind]));
  };
  const observers = KINDS.map((kind) => {
    const observer = new InfiniteQueryObserver<Page, Error, InfiniteData<Page>, string[], number>(
      client,
      {
        queryKey: ['list', kind],
        queryFn: async () => [kind],
        initialPageParam: 0,
        getNextPageParam: () => undefined,
      },
    );
    latest[kind] = observer.trackResult(observer.getCurrentResult());
    return observer;
  });
  KINDS.forEach((kind, i) => {
    observers[i]?.subscribe(() => {
      latest[kind] = observers[i]?.trackResult(observers[i].getCurrentResult()) as Snapshot;
      // Svelte draws again after the notifications of one batch, not between them.
      queueMicrotask(draw);
    });
  });
  draw();
  return {
    settled: () => settled,
    stop: () => {
      for (const observer of observers) observer.destroy();
    },
  };
}

describe('listsSettled', () => {
  it('is true once every list has answered, however quickly they answer', async () => {
    const lists = openLists();
    expect(lists.settled()).toBe(false);
    await new Promise((resolve) => setTimeout(resolve, 50));
    expect(lists.settled()).toBe(true);
    lists.stop();
  });

  it('is false while any list is still pending', () => {
    expect(listsSettled([{ isPending: false }, { isPending: true }, { isPending: false }])).toBe(
      false,
    );
  });
});
