import { QueryClient, QueryObserver } from '@tanstack/svelte-query';
import { describe, expect, it } from 'vitest';
import type { CommentWithFiles, Page } from '../../lib/ipc/bindings';
import { COMMENTS_FAILED, commentsNotice } from './comments-notice';
import { buildFeed } from './feed';

const lines: Page[] = [{ date: '2026-10-19', entry_count: 1, word_count: 2, entries: [] }];
const comment = { comment: { id: 'c1', created_at: 0 } } as unknown as CommentWithFiles;

describe('commentsNotice', () => {
  it('says so when comments fail while a Module offers them', () => {
    expect(commentsNotice(true, { isError: true })).toBe(COMMENTS_FAILED);
  });
  it('says nothing when they load, or when no Module offers them', () => {
    expect(commentsNotice(true, { isError: false })).toBeNull();
    expect(commentsNotice(false, { isError: true })).toBeNull();
  });
});

describe('the Journal when comments cannot load', () => {
  it('keeps the lines, offers a retry, and brings the comments in on retry', async () => {
    const client = new QueryClient({ defaultOptions: { queries: { retry: false } } });
    let calls = 0;
    const observer = new QueryObserver<CommentWithFiles[]>(client, {
      queryKey: ['todo', 'comments-on-days', '2026-10-19', '2026-10-20'],
      queryFn: async () => {
        calls += 1;
        if (calls === 1) throw new Error('offline');
        return [comment];
      },
    });
    // The first load fails: the lines (no comments) still make the feed.
    await observer.refetch();
    const failed = observer.getCurrentResult();
    expect(failed.isError).toBe(true);
    expect(commentsNotice(true, failed)).toBe(COMMENTS_FAILED);
    const feed = buildFeed(lines, '2026-10-20', true, failed.data ?? []);
    const day = feed.find((i) => i.kind === 'page' && i.page.date === '2026-10-19');
    expect(day?.kind === 'page' && day.page.entry_count).toBe(1);

    // The retry (what the banner's button calls) brings the comments in.
    await observer.refetch();
    const loaded = observer.getCurrentResult();
    expect(commentsNotice(true, loaded)).toBeNull();
    expect(loaded.data).toEqual([comment]);
    client.clear();
  });
});
