import { describe, expect, it } from 'vitest';
import { PendingFiles } from '../../lib/attachments/pending.svelte';
import type { StagedFile } from '../../lib/ipc/bindings';
import type { CommentTaskStanding, JournalCommentsContribution } from '../../lib/router';
import {
  blurFinishes,
  COMMENT_DRAFT_KEY,
  commentDrafts,
  exitFinishes,
  mayCloseSheet,
  needsAsk,
  parkBox,
  runDismiss,
} from './comment-mode';
import { CommentMode } from './comment-mode.svelte';
import { Composer } from './composer';
import { newEntry } from './new-entry.svelte';

const task = { id: 't1', title: 'Water the plants' };

const fresh = () =>
  new PendingFiles({
    importFile: async (f) => ({ sha256: f.name, name: f.name, size: 1 }) as StagedFile,
    importPath: async () => ({}) as StagedFile,
    pick: async () => [],
    makePreview: () => null,
    freePreview: () => {},
  });

/** A writing box holding a comment in the given state, and everything that could come of it. */
async function box(deleted: boolean, text: string, withFile: boolean) {
  const data = new Map([[COMMENT_DRAFT_KEY, JSON.stringify({ text: 'kept', task })]]);
  const posted: string[] = [];
  const lines: string[] = [];
  const todo = {
    standing: async (): Promise<CommentTaskStanding> =>
      deleted ? { state: 'gone', title: '' } : { state: 'open', title: task.title },
    post: async (_: string, body: string) => {
      posted.push(body);
      return null;
    },
  } as unknown as JournalCommentsContribution;
  const mode = new CommentMode<PendingFiles>(
    () => todo,
    commentDrafts({
      getItem: (k) => data.get(k) ?? null,
      setItem: (k, v) => void data.set(k, v),
      removeItem: (k) => void data.delete(k),
    }),
  );
  await mode.restore();
  mode.input(text);
  const save = async () => {
    lines.push('line');
    return { id: 'e1' };
  };
  const composer = new Composer({
    create: save,
    update: save,
    move: async () => {},
    discard: async () => {},
    drop: async () => {},
    attach: save,
    setTimer: () => () => {},
    newSessionId: () => 's',
    onError: () => {},
  });
  const pending = fresh();
  if (withFile) pending.add([{ kind: 'file', file: new File(['x'], 'photo.jpg') }]);
  await pending.settled();
  composer.files = pending.ready;
  return { mode, composer, pending, posted, lines };
}

const states = [
  { state: 'task picked, text only', deleted: false, text: 'hi', withFile: false },
  { state: 'task picked, file only', deleted: false, text: '', withFile: true },
  { state: 'task picked, text and file', deleted: false, text: 'hi', withFile: true },
  { state: 'task deleted, text only', deleted: true, text: 'hi', withFile: false },
  { state: 'task deleted, file only', deleted: true, text: '', withFile: true },
  { state: 'task deleted, text and file', deleted: true, text: 'hi', withFile: true },
];

describe('every way out of both writing boxes, for every state of a comment', () => {
  it.each(states)(
    '$state: only Enter or the tick posts, and nothing becomes a Journal line',
    async ({ deleted, text, withFile }) => {
      const b = await box(deleted, text, withFile);
      const { commenting, comment } = b.mode;
      expect(commenting).toBe(true);
      expect(comment, 'the comment the box holds').toMatchObject({ id: task.id });

      // Esc, click outside (the Journal's box), blur, Back, hide, close, leaving the box.
      for (const exit of ['escape', 'back', 'hidden', 'closing', 'leave'] as const)
        expect(exitFinishes(exit, commenting), exit).toBe(false);
      expect(blurFinishes(commenting, false), 'blur').toBe(false);

      // Screen change asks.
      expect(needsAsk(comment, text, withFile), 'screen change').toBe(true);

      // Esc, click outside, Back and a pull on the New entry box: it asks, whichever way it closes.
      const asked: string[] = [];
      const fx = {
        ask: async () => {
          asked.push('ask');
          return 'keep' as const;
        },
        discard: () => asked.push('discard'),
      };
      const closed = await mayCloseSheet(comment, text, withFile, {
        ...fx,
        post: async () => true,
      });
      expect(closed, 'New entry stays open').toBe(false);
      await runDismiss(comment, text, withFile, {
        ...fx,
        finish: async () => void asked.push('finish'),
        post: async () => void asked.push('post'),
        cancel: () => asked.push('cancel'),
        close: () => asked.push('close'),
      });
      expect(asked).toEqual(['ask', 'ask']);

      // New entry over the Journal's box: the box takes the focus instead.
      newEntry.boxCommenting = () => b.mode.commenting;
      newEntry.longPress(true);
      expect(newEntry.open, 'New entry over the box').toBe(false);
      newEntry.boxCommenting = null;

      // Todo off: the box lets the comment go, and what it holds then saves nothing.
      parkBox(b.mode, b.pending, b.composer, text, fresh);
      await b.composer.finish();
      expect(b.mode.commenting).toBe(false);
      expect(b.lines).toEqual([]);
      expect(b.posted).toEqual([]);

      // Enter or the tick: posts to a picked task; a deleted one needs another pick first.
      await b.mode.restore();
      expect(await b.mode.send(text, b.mode.takeFiles()?.ready ?? [])).toBe(!deleted);
      expect(b.posted).toEqual(deleted ? [] : [text]);
      expect(b.lines).toEqual([]);
    },
  );
});
