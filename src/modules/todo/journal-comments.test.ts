import { QueryClient, QueryObserver } from '@tanstack/svelte-query';
import { describe, expect, it } from 'vitest';
import type { CommentWithFiles } from '../../lib/ipc/bindings';
import { journalComments } from './journal-comments';
import { todoKeys } from './queries';

describe("journalComments (the Journal's view of Todo comments)", () => {
  it('keys its days under the Todo key, so every Todo change reloads them', async () => {
    const client = new QueryClient({ defaultOptions: { queries: { retry: false } } });
    let loads = 0;
    const observer = new QueryObserver<CommentWithFiles[]>(client, {
      queryKey: journalComments.key('2026-10-19', '2026-10-20'),
      queryFn: async () => {
        loads += 1;
        return [];
      },
    });
    const unsubscribe = observer.subscribe(() => {});
    await new Promise((r) => setTimeout(r, 0));
    expect(loads).toBe(1);
    expect(journalComments.key('2026-10-19', '2026-10-20').slice(0, 1)).toEqual([...todoKeys.all]);
    // What invalidateTodo does after a write, a Todo event, or a sync.
    await client.invalidateQueries({ queryKey: todoKeys.all });
    expect(loads).toBe(2);
    unsubscribe();
    client.clear();
  });

  it('opens the Task of a Comment in Todo', () => {
    expect(journalComments.openTask('t9')).toBe('/todo?task=t9');
  });
});
