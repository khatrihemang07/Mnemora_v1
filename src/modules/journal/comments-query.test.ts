import { QueryClient, QueryObserver } from '@tanstack/svelte-query';
import { describe, expect, it } from 'vitest';
import type { CommentWithFiles } from '../../lib/ipc/bindings';
import type { JournalCommentsContribution } from '../../lib/router';
import { commentsWithin } from './feed';
import { commentsQuery } from './queries';

describe('the comments query', () => {
  it('asks for nothing until the Pages of this window have loaded', async () => {
    const asked: string[] = [];
    const todo = {
      key: (first: string, last: string) => ['todo', 'comments', first, last],
      load: async (first: string) => {
        asked.push(first);
        return [];
      },
    } as unknown as JournalCommentsContribution;
    const client = new QueryClient();
    const waiting = commentsQuery(todo, false, { first: '0001-01-01', last: '2026-10-20' }, 'UTC');
    const observer = new QueryObserver(client, waiting);
    const stop = observer.subscribe(() => {});
    expect(asked).toEqual([]);
    observer.setOptions(
      commentsQuery(todo, true, { first: '2026-10-10', last: '2026-10-20' }, 'UTC'),
    );
    expect(asked).toEqual(['2026-10-10']);
    stop();
  });

  it('shows none of an earlier window’s days while the next range loads', () => {
    const on = (date: string) =>
      ({ comment: { created_at: new Date(`${date}T12:00`).getTime() } }) as CommentWithFiles;
    const held = [on('2020-01-05'), on('2026-10-12')];
    expect(commentsWithin(held, { first: '2026-10-10', last: '2026-10-20' })).toEqual([held[1]]);
  });
});
