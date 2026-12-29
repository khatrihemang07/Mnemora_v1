import { describe, expect, it } from 'vitest';
import type { StagedFile } from '../../lib/ipc/bindings';
import type { CommentTaskStanding, JournalCommentsContribution } from '../../lib/router';
import {
  blurFinishes,
  COMMENT_DRAFT_KEY,
  type CommentDraft,
  type CommentLeaveAnswer,
  clearBoxFiles,
  commentAddedMessage,
  commentDrafts,
  dismissPlan,
  draftOf,
  exitFinishes,
  mayCloseSheet,
  needsAsk,
  parseDraft,
  restoreOf,
  runDismiss,
} from './comment-mode';
import { CommentLeaveQuestion, CommentMode } from './comment-mode.svelte';
import { Composer } from './composer';

const task = { id: 't1', title: 'Water the plants' };
const file = { name: 'photo.jpg' } as StagedFile;

function memory() {
  const data = new Map<string, string>();
  return {
    data,
    getItem: (k: string) => data.get(k) ?? null,
    setItem: (k: string, v: string) => void data.set(k, v),
    removeItem: (k: string) => void data.delete(k),
  };
}

function fakeTodo(
  opts: { standing?: CommentTaskStanding | Error; post?: string | null; postThrows?: boolean } = {},
) {
  const posted: { taskId: string; body: string; files: StagedFile[] }[] = [];
  const contribution = {
    key: () => [],
    load: async () => [],
    openTask: (id: string) => `/todo?task=${id}`,
    openTasks: async () => [],
    pickerRows: (tasks) => tasks,
    post: async (taskId, body, files) => {
      posted.push({ taskId, body, files });
      if (opts.postThrows) throw new Error('boom');
      return opts.post ?? null;
    },
    standing: async () => {
      if (opts.standing instanceof Error) throw opts.standing;
      return opts.standing ?? { state: 'open', title: task.title };
    },
  } satisfies JournalCommentsContribution;
  return { contribution, posted };
}

function setup(opts: Parameters<typeof fakeTodo>[0] = {}, on = true) {
  const store = memory();
  const todo = fakeTodo(opts);
  let enabled = on;
  const mode = new CommentMode(() => (enabled ? todo.contribution : null), commentDrafts(store));
  return {
    mode,
    store,
    posted: todo.posted,
    switchTodo: (v: boolean) => (enabled = v),
    stored: () => parseDraft(store.getItem(COMMENT_DRAFT_KEY)),
  };
}

describe('the comment draft', () => {
  it('is kept under a key with ".draft." so the draft store writes it to the file', () => {
    expect(COMMENT_DRAFT_KEY).toContain('.draft.');
  });

  it('exists only for written text on a task: blank text or no task keeps nothing', () => {
    expect(draftOf('  \n ', task)).toBeNull();
    expect(draftOf('hello', null)).toBeNull();
    expect(draftOf('hello', task)).toEqual({ text: 'hello', task });
  });

  it('reads back only a well-formed draft', () => {
    expect(parseDraft(null)).toBeNull();
    expect(parseDraft('not json')).toBeNull();
    expect(parseDraft(JSON.stringify({ text: 'x' }))).toBeNull();
    const draft: CommentDraft = { text: 'x', task };
    expect(parseDraft(JSON.stringify(draft))).toEqual(draft);
  });

  it('writes, reads and removes through storage', () => {
    const store = memory();
    const drafts = commentDrafts(store);
    drafts.keep({ text: 'a', task });
    expect(drafts.read()).toEqual({ text: 'a', task });
    drafts.keep(null);
    expect(store.data.has(COMMENT_DRAFT_KEY)).toBe(false);
    expect(drafts.read()).toBeNull();
  });
});

describe('restoring a kept comment', () => {
  const draft: CommentDraft = { text: 'kept', task };

  it('puts an open or done Task back as the target (done ones still take the Comment)', () => {
    expect(restoreOf(draft, { state: 'open', title: 'Water the plants' })).toEqual({
      target: { id: 't1', title: 'Water the plants' },
      orphan: null,
    });
    expect(restoreOf(draft, { state: 'done', title: 'Renamed' })).toEqual({
      target: { id: 't1', title: 'Renamed' },
      orphan: null,
    });
  });

  it('a deleted Task leaves the text waiting for another pick, with no target', () => {
    expect(restoreOf(draft, { state: 'gone', title: '' })).toEqual({
      target: null,
      orphan: 't1',
    });
  });
});

describe('when a written comment asks before the screen changes', () => {
  it('asks only with a task picked and something written or attached', () => {
    expect(needsAsk(task, '', false)).toBe(false);
    expect(needsAsk(task, '  ', false)).toBe(false);
    expect(needsAsk(task, 'hi', false)).toBe(true);
    expect(needsAsk(task, '', true)).toBe(true);
    expect(needsAsk(null, 'hi', false)).toBe(false);
  });
});

describe('CommentMode', () => {
  it('picking a task aims the box at it, and cancelling returns it to Journal lines', () => {
    const { mode, stored } = setup();
    expect(mode.commenting).toBe(false);

    mode.pick(task, 'half a thought');
    expect(mode.commenting).toBe(true);
    expect(mode.target).toEqual(task);
    expect(stored()).toEqual({ text: 'half a thought', task });

    mode.cancel();
    expect(mode.commenting).toBe(false);
    expect(mode.target).toBeNull();
    expect(stored()).toBeNull();
  });

  it('keeps every change of the text as the draft, and blank text keeps nothing', () => {
    const { mode, stored } = setup();
    mode.pick(task, '');
    expect(stored()).toBeNull();
    mode.input('one');
    expect(stored()?.text).toBe('one');
    mode.input('one two');
    expect(stored()?.text).toBe('one two');
    mode.input('   ');
    expect(stored()).toBeNull();
  });

  it('posts the text with its files to the picked Task, then the box is back to Journal lines', async () => {
    const { mode, posted, stored } = setup();
    mode.pick(task, 'Done');
    const ok = await mode.send('  Done  ', [file]);
    expect(ok).toBe(true);
    expect(posted).toEqual([{ taskId: 't1', body: 'Done', files: [file] }]);
    expect(mode.commenting).toBe(false);
    expect(stored()).toBeNull();
  });

  it('posts files alone, but never a blank comment', async () => {
    const { mode, posted } = setup();
    mode.pick(task, '');
    expect(await mode.send('', [])).toBe(false);
    expect(await mode.send('  ', [])).toBe(false);
    expect(posted).toHaveLength(0);
    expect(await mode.send('', [file])).toBe(true);
    expect(posted).toHaveLength(1);
  });

  it('a failed post shows why, keeps the task and the draft, and posts nothing else', async () => {
    const { mode, stored } = setup({ post: 'The task was deleted' });
    mode.pick(task, 'keep me');
    expect(await mode.send('keep me', [])).toBe(false);
    expect(mode.error).toBe('The task was deleted');
    expect(mode.target).toEqual(task);
    expect(stored()?.text).toBe('keep me');
  });

  it('a post that throws is reported the same way, and keeps the text', async () => {
    const { mode, stored } = setup({ postThrows: true });
    mode.pick(task, 'keep me');
    expect(await mode.send('keep me', [])).toBe(false);
    expect(mode.error).toBe('boom');
    expect(stored()?.text).toBe('keep me');
  });

  it('comes back at the next launch, still unposted, on the same Task', async () => {
    const first = setup();
    first.mode.pick(task, 'from yesterday');
    first.mode.input('from yesterday, edited');

    const again = new CommentMode(() => fakeTodo().contribution, commentDrafts(first.store));
    const text = await again.restore();
    expect(text).toBe('from yesterday, edited');
    expect(again.target).toEqual(task);
    expect(again.commenting).toBe(true);
    expect(first.posted).toHaveLength(0);
  });

  it('a deleted Task: the text comes back and waits for a pick or a cancel', async () => {
    const { mode, store, posted } = setup({ standing: { state: 'gone', title: '' } });
    store.setItem(COMMENT_DRAFT_KEY, JSON.stringify({ text: 'still mine', task }));
    expect(await mode.restore()).toBe('still mine');
    expect(mode.target).toBeNull();
    expect(mode.commenting).toBe(true);
    expect(await mode.send('still mine', [])).toBe(false);
    expect(posted).toHaveLength(0);

    mode.pick({ id: 't2', title: 'Another' }, 'still mine');
    expect(mode.target).toEqual({ id: 't2', title: 'Another' });
    expect(mode.commenting).toBe(true);
  });

  it('a completed Task still takes the Comment', async () => {
    const { mode, store, posted } = setup({
      standing: { state: 'done', title: 'Water the plants' },
    });
    store.setItem(COMMENT_DRAFT_KEY, JSON.stringify({ text: 'finished later', task }));
    await mode.restore();
    expect(await mode.send('finished later', [])).toBe(true);
    expect(posted[0]?.taskId).toBe('t1');
  });

  it('with Todo off the Comment waits: parking clears the box state but keeps the draft', async () => {
    const { mode, stored, switchTodo, posted } = setup();
    mode.pick(task, 'waiting');
    mode.park();
    expect(mode.commenting).toBe(false);
    expect(stored()?.text).toBe('waiting');

    switchTodo(false);
    expect(await mode.restore()).toBeNull();
    expect(posted).toHaveLength(0);
    expect(stored()?.text).toBe('waiting');

    switchTodo(true);
    expect(await mode.restore()).toBe('waiting');
    expect(mode.target).toEqual(task);
  });

  it('a Task that cannot be read yet keeps the draft for the next try', async () => {
    const { mode, stored } = setup({ standing: new Error('offline') });
    mode.pick(task, 'still here');
    await mode.restore();
    expect(mode.commenting).toBe(true);
    expect(stored()?.text).toBe('still here');
  });

  it('restores nothing when no draft was kept', async () => {
    const { mode } = setup();
    expect(await mode.restore()).toBeNull();
    expect(mode.commenting).toBe(false);
  });
});

describe('leaving the box while a comment is written', () => {
  it('no exit finishes a comment: Esc, a click away, Back, hiding, closing and leaving post and save nothing', () => {
    const exits = ['blur', 'escape', 'back', 'hidden', 'closing', 'leave'] as const;
    for (const exit of exits) expect(exitFinishes(exit, true)).toBe(false);
  });

  it('a Journal line is still finished by every exit', () => {
    const exits = ['blur', 'escape', 'back', 'hidden', 'closing', 'leave'] as const;
    for (const exit of exits) expect(exitFinishes(exit, false)).toBe(true);
  });

  it('the screen-change question answers post, discard or keep editing, one way each', async () => {
    const question = new CommentLeaveQuestion();
    const pending = question.ask();
    expect(question.open).toBe(true);
    question.answer('keep');
    expect(await pending).toBe('keep');
    expect(question.open).toBe(false);

    expect(
      await Promise.resolve().then(() => {
        const p = question.ask();
        question.answer('post');
        return p;
      }),
    ).toBe('post');
    expect(
      await Promise.resolve().then(() => {
        const p = question.ask();
        question.answer('discard');
        return p;
      }),
    ).toBe('discard');
  });

  it('discarding drops the picked Task and the draft, so nothing is kept', () => {
    const { mode, stored } = setup();
    mode.pick(task, 'gone soon');
    mode.cancel();
    expect(mode.commenting).toBe(false);
    expect(stored()).toBeNull();
  });
});

describe('closing the New entry box', () => {
  it('finishes an Entry when no task is picked, whatever is written', () => {
    expect(dismissPlan(null, 'Some words', false)).toBe('finish');
    expect(dismissPlan(null, '', false)).toBe('finish');
  });

  it('asks when a picked task has text or a file', () => {
    expect(dismissPlan(task, 'Watered', false)).toBe('ask');
    expect(dismissPlan(task, '  ', true)).toBe('ask');
  });

  it('forgets the picked task, posting nothing, when nothing is written or attached', () => {
    expect(dismissPlan(task, '', false)).toBe('forget');
    expect(dismissPlan(task, '   ', false)).toBe('forget');
  });
});

describe('the message after a comment is posted from the New entry box', () => {
  it('names the task', () => {
    expect(commentAddedMessage(task.title)).toBe('Comment added to Water the plants');
  });
});

describe('a second post while the first is running', () => {
  it('posts once: a repeated Enter or tick does not send the same comment again', async () => {
    const { mode, posted } = setup();
    mode.pick(task, 'Done');
    const first = mode.send('Done', [file]);
    const second = await mode.send('Done', [file]);
    expect(second).toBe(false);
    expect(await first).toBe(true);
    expect(posted).toHaveLength(1);
  });
});

describe('a blur that leaves the box', () => {
  it('never finishes a comment, and does not finish a Journal line while the task picker has the focus', () => {
    expect(blurFinishes(false, false)).toBe(true);
    expect(blurFinishes(false, true)).toBe(false);
    expect(blurFinishes(true, false)).toBe(false);
  });
});

describe('closing the New entry box with a task picked', () => {
  function sheet(plan: { target: typeof task | null; text: string; attached: boolean }) {
    const calls: string[] = [];
    return {
      calls,
      run: () =>
        runDismiss(plan.target, plan.text, plan.attached, {
          finish: async () => void calls.push('finish'),
          ask: async () => {
            calls.push('ask');
            return answer;
          },
          post: async () => void calls.push('post'),
          discard: () => void calls.push('discard'),
          cancel: () => void calls.push('cancel'),
          close: () => void calls.push('close'),
        }),
    };
  }
  let answer: 'post' | 'discard' | 'keep' = 'keep';

  it('with no task picked, saves as usual and closes', async () => {
    const s = sheet({ target: null, text: 'hi', attached: false });
    await s.run();
    expect(s.calls).toEqual(['finish']);
  });

  it('with a task and nothing written, closes and forgets the pick without posting', async () => {
    const s = sheet({ target: task, text: '  ', attached: false });
    await s.run();
    expect(s.calls).toEqual(['cancel', 'close']);
  });

  it('with a task and text, asks, and posts only on Post', async () => {
    answer = 'post';
    const s = sheet({ target: task, text: 'hi', attached: false });
    await s.run();
    expect(s.calls).toEqual(['ask', 'post']);
  });

  it('Discard drops the comment and closes, posting nothing', async () => {
    answer = 'discard';
    const s = sheet({ target: task, text: 'hi', attached: true });
    await s.run();
    expect(s.calls).toEqual(['ask', 'discard', 'close']);
  });

  it('Keep editing does nothing: the box stays open and nothing is posted or saved', async () => {
    answer = 'keep';
    const s = sheet({ target: task, text: 'hi', attached: false });
    await s.run();
    expect(s.calls).toEqual(['ask']);
  });
});

describe('a blank pick leaves a kept comment alone', () => {
  it('picking a Task with nothing typed does not erase the draft that is kept', () => {
    const { mode, store, stored } = setup();
    store.setItem(COMMENT_DRAFT_KEY, JSON.stringify({ text: 'kept last time', task }));
    mode.pick({ id: 't2', title: 'Another' }, '');
    expect(stored()).toEqual({ text: 'kept last time', task });
  });
});

describe('mayCloseSheet', () => {
  function fx(answer: CommentLeaveAnswer, posts = true) {
    const calls: string[] = [];
    return {
      calls,
      effects: {
        ask: async () => {
          calls.push('ask');
          return answer;
        },
        post: async () => {
          calls.push('post');
          return posts;
        },
        discard: () => void calls.push('discard'),
      },
    };
  }

  it('Keep editing refuses the close, so a sheet that is asked to close stays on screen', async () => {
    const f = fx('keep');
    expect(await mayCloseSheet(task, 'hi', false, f.effects)).toBe(false);
    expect(f.calls).toEqual(['ask']);
  });

  it('Post posts first and allows the close only when the post worked', async () => {
    const ok = fx('post', true);
    expect(await mayCloseSheet(task, 'hi', false, ok.effects)).toBe(true);
    expect(ok.calls).toEqual(['ask', 'post']);
    const failed = fx('post', false);
    expect(await mayCloseSheet(task, 'hi', false, failed.effects)).toBe(false);
  });

  it('Discard drops the comment and allows the close', async () => {
    const f = fx('discard');
    expect(await mayCloseSheet(task, '', true, f.effects)).toBe(true);
    expect(f.calls).toEqual(['ask', 'discard']);
  });

  it('asks nothing when no Task is picked or nothing is written', async () => {
    const none = fx('keep');
    expect(await mayCloseSheet(null, 'hi', false, none.effects)).toBe(true);
    expect(await mayCloseSheet(task, '  ', false, none.effects)).toBe(true);
    expect(none.calls).toEqual([]);
  });
});

describe('the leave question', () => {
  it('asked twice, one answer settles both: the first is never stranded', async () => {
    const question = new CommentLeaveQuestion();
    const first = question.ask();
    const second = question.ask();
    question.answer('discard');
    expect(await Promise.all([first, second])).toEqual(['discard', 'discard']);
    const next = question.ask();
    question.answer('post');
    expect(await next).toBe('post');
  });

  it('tells its host about "Keep editing", and only that, so focus can go back to the box', async () => {
    let kept = 0;
    const question = new CommentLeaveQuestion(() => kept++);
    for (const answer of ['post', 'discard', 'keep'] as const) {
      const asked = question.ask();
      question.answer(answer);
      await asked;
    }
    expect(kept).toBe(1);
  });
});

describe('a kept comment comes back only into an empty box', () => {
  const kept = { text: 'kept last time', task };
  function started() {
    const s = setup();
    s.store.setItem(COMMENT_DRAFT_KEY, JSON.stringify(kept));
    return s;
  }

  it('text typed while it is being read stays a Journal line, and the comment stays kept', async () => {
    const { mode, stored } = started();
    let typed = '';
    const restoring = mode.restore(() => typed === '');
    typed = 'typed first';
    mode.input(typed);
    expect(await restoring).toBeNull();
    expect(mode.commenting).toBe(false);
    expect(stored()).toEqual(kept);
    expect(await mode.restore(() => true)).toBe('kept last time');
  });

  it('a comment written for the typed text does not overwrite the one still waiting', async () => {
    const { mode } = started();
    const other = { id: 't2', title: 'Another' };
    mode.pick(other, 'typed first');
    expect(await mode.send('typed first', [])).toBe(true);
    expect(await mode.restore()).toBe('kept last time');
    expect(mode.target?.id).toBe(task.id);
  });

  it('cancelling a pick made with nothing typed keeps it too', async () => {
    const { mode } = started();
    mode.pick({ id: 't2', title: 'Another' }, '');
    mode.cancel();
    expect(await mode.restore()).toBe('kept last time');
  });
});

describe('while a comment is being posted', () => {
  it('says so from the wait for files until the post ends, and takes no second post', async () => {
    const { mode, posted } = setup();
    mode.pick(task, 'once');
    let arrive: (files: StagedFile[]) => void = () => {};
    const first = mode.send('once', () => new Promise<StagedFile[]>((r) => (arrive = r)));
    expect(mode.sending).toBe(true);
    expect(await mode.send('once', [])).toBe(false);
    arrive([file]);
    expect(await first).toBe(true);
    expect(mode.sending).toBe(false);
    expect(posted).toEqual([{ taskId: 't1', body: 'once', files: [file] }]);
  });
});

describe('dropping the files of a comment', () => {
  it('leaves none for the Journal line: finishing afterwards attaches nothing', async () => {
    const attached: string[] = [];
    const composer = new Composer({
      create: async () => ({ id: 'e1' }),
      update: async () => {},
      move: async () => {},
      discard: async () => {},
      drop: async () => {},
      attach: async () => {
        attached.push('attach');
        return { id: 'e1' };
      },
      setTimer: () => () => {},
      newSessionId: () => 's',
      onError: () => {},
    });
    let waiting = [file];
    composer.files = waiting;
    clearBoxFiles(
      {
        clear: () => {
          waiting = [];
        },
        get ready() {
          return waiting;
        },
      },
      composer,
    );
    await composer.finish();
    expect(attached).toEqual([]);
  });
});
