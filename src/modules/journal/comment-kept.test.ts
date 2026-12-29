import { describe, expect, it } from 'vitest';
import type { CommentTaskStanding, JournalCommentsContribution } from '../../lib/router';
import { commentDrafts, WAITING_DRAFT_KEY } from './comment-mode';
import { CommentMode } from './comment-mode.svelte';

const task = (id: string) => ({ id, title: id });

function memory() {
  const data = new Map<string, string>();
  return {
    getItem: (k: string) => data.get(k) ?? null,
    setItem: (k: string, v: string) => void data.set(k, v),
    removeItem: (k: string) => void data.delete(k),
  };
}

const todo = {
  standing: async (id: string): Promise<CommentTaskStanding> => ({ state: 'open', title: id }),
  post: async () => null,
} as unknown as JournalCommentsContribution;

/** Restores and posts whatever is kept, one comment after another: the texts in the order shown. */
async function comeBack(mode: CommentMode<string>) {
  const shown: [string, string | null][] = [];
  for (let text = await mode.restore(); text !== null; text = await mode.restore()) {
    shown.push([text, mode.takeFiles()]);
    await mode.send(text || 'files', []);
  }
  return shown;
}

describe('a kept comment the box has not shown', () => {
  it('is never overwritten, however many are written past it', async () => {
    const store = memory();
    // Three visits, each writing a comment before the kept one was brought back.
    for (const n of ['one', 'two', 'three'])
      new CommentMode<string>(() => todo, commentDrafts(store)).pick(task(n), n);
    const shown = await comeBack(new CommentMode<string>(() => todo, commentDrafts(store)));
    expect(shown.map(([text]) => text).sort()).toEqual(['one', 'three', 'two']);
  });

  it('reads a waiting comment stored by itself, as earlier versions stored it', () => {
    const store = memory();
    store.setItem(WAITING_DRAFT_KEY, JSON.stringify({ text: 'old', task: task('t') }));
    expect(commentDrafts(store).read()?.text).toBe('old');
  });
});

describe('a parked comment when another is picked', () => {
  it('keeps its files and gives them back with its own text, even on the same task', async () => {
    const mode = new CommentMode<string>(() => todo, commentDrafts(memory()));
    mode.pick(task('t'), 'first');
    mode.park('first.jpg', true);
    mode.pick(task('t'), 'second');
    await mode.send('second', []);
    expect(await comeBack(mode)).toEqual([['first', 'first.jpg']]);
  });

  it('keeps a comment of files alone, and every one parked after it', async () => {
    const mode = new CommentMode<string>(() => todo, commentDrafts(memory()));
    mode.pick(task('a'), '');
    mode.park('a.jpg', false);
    mode.pick(task('b'), '');
    mode.park('b.jpg', false);
    expect((await comeBack(mode)).map(([, files]) => files).sort()).toEqual(['a.jpg', 'b.jpg']);
  });
});
