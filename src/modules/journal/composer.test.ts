import { describe, expect, it } from 'vitest';
import type { StagedFile } from '../../lib/ipc/bindings';
import { Composer, SAVE_PAUSE_MS } from './composer';

function setup(
  opts: {
    failCreate?: boolean;
    failUpdate?: boolean;
    failMove?: boolean;
    failDiscard?: boolean;
    failAttach?: boolean;
  } = {},
) {
  const calls: string[] = [];
  const errors: unknown[] = [];
  let timer: (() => void) | null = null;
  let sessions = 0;
  const c = new Composer({
    create: async (text, session, pageDate) => {
      calls.push(`create:${text}:${session}${pageDate ? `@${pageDate}` : ''}`);
      if (opts.failCreate) throw new Error('nope');
      return { id: 'e1' };
    },
    update: async (id, text, session) => {
      calls.push(`update:${id}:${text}:${session}`);
      if (opts.failUpdate) throw new Error('nope');
    },
    attach: async (id, text, session, pageDate, files) => {
      calls.push(
        `attach:${id ?? 'new'}:${text}:${session}${pageDate ? `@${pageDate}` : ''}:${files.map((f) => f.name).join('+')}`,
      );
      if (opts.failAttach) throw new Error('nope');
      return { id: id ?? 'e9' };
    },
    move: async (id, date) => {
      calls.push(`move:${id}:${date}`);
      if (opts.failMove) throw new Error('nope');
    },
    discard: async (id) => {
      calls.push(`discard:${id}`);
      if (opts.failDiscard) throw new Error('nope');
    },
    drop: async (id) => {
      calls.push(`drop:${id}`);
    },
    setTimer: (fn, ms) => {
      expect(ms).toBe(SAVE_PAUSE_MS);
      timer = fn;
      return () => {
        timer = null;
      };
    },
    newSessionId: () => `s${++sessions}`,
    onError: (e) => errors.push(e),
  });
  const settle = () => new Promise((r) => setTimeout(r, 0));
  return { c, calls, errors, fire: () => timer?.(), settle, hasTimer: () => timer !== null };
}

const staged = (name: string): StagedFile => ({
  sha256: 'a'.repeat(64),
  name,
  mime: 'image/png',
  size: 3,
  width: 1,
  height: 1,
  thumb: true,
});

describe('Composer with files', () => {
  it('creates an Entry of files alone when finished, with blank text', async () => {
    const { c, calls, settle } = setup();
    c.files = [staged('a.png')];
    expect(await c.finish()).toBe(true);
    await settle();
    expect(calls).toEqual(['attach:new::s1:a.png']);
    expect(c.lastFinishedId).toBe('e9');
    expect(c.files).toEqual([]);
  });

  it('attaches the files to the Entry already created from the text', async () => {
    const { c, calls, settle } = setup();
    c.input('hello');
    await settle();
    c.files = [staged('b.png')];
    expect(await c.finish()).toBe(true);
    expect(calls).toEqual(['create:hello:s1', 'attach:e1:hello:s1:b.png']);
  });

  it('keeps an Entry whose text was cleared when it has files', async () => {
    const { c, calls, settle } = setup();
    c.input('hello');
    await settle();
    c.files = [staged('b.png')];
    c.input('');
    expect(c.cleared).toBe(false);
    expect(await c.finish()).toBe(true);
    expect(calls).toEqual(['create:hello:s1', 'attach:e1::s1:b.png']);
  });

  it('keeps the files and the text when attaching fails', async () => {
    const { c, errors } = setup({ failAttach: true });
    c.input('x');
    c.files = [staged('b.png')];
    expect(await c.finish()).toBe(false);
    expect(errors).toHaveLength(1);
    expect(c.files).toHaveLength(1);
    expect(c.unsaved).toBe(true);
  });
});

describe('Composer', () => {
  it('never creates from blank text', async () => {
    const { c, calls, settle } = setup();
    c.input('');
    c.input('   \n ');
    await settle();
    expect(calls).toEqual([]);
    expect(await c.finish()).toBe(true);
    expect(calls).toEqual([]);
  });

  it('creates once on the first visible character, then updates after the pause', async () => {
    const { c, calls, fire, settle, hasTimer } = setup();
    c.input('h');
    c.input('he');
    await settle();
    expect(c.phase).toBe('editing');
    expect(calls).toEqual(['create:h:s1']);
    // typed while creating: saved after the pause
    expect(hasTimer()).toBe(true);
    fire();
    await settle();
    expect(calls).toEqual(['create:h:s1', 'update:e1:he:s1']);
    c.input('hel');
    c.input('hell');
    fire();
    await settle();
    expect(calls.slice(2)).toEqual(['update:e1:hell:s1']);
  });

  it('finishing flushes the pending text, clears, and starts a new session', async () => {
    const { c, calls, settle } = setup();
    c.input('a');
    await settle();
    c.input('a b');
    expect(await c.finish()).toBe(true);
    expect(calls).toEqual(['create:a:s1', 'update:e1:a b:s1']);
    expect(c.text).toBe('');
    expect(c.phase).toBe('idle');
    c.input('next');
    await settle();
    expect(calls[2]).toBe('create:next:s2');
  });

  it('finishing right after the first character waits for the create', async () => {
    const { c, calls } = setup();
    c.input('x');
    c.input('xy');
    expect(await c.finish()).toBe(true);
    expect(calls).toEqual(['create:x:s1', 'update:e1:xy:s1']);
  });

  it('a failed create keeps the text, reports, and retries on the next keystroke', async () => {
    const { c, errors, settle } = setup({ failCreate: true });
    c.input('x');
    await settle();
    expect(errors).toHaveLength(1);
    expect(c.phase).toBe('idle');
    expect(c.text).toBe('x');
    expect(await c.finish()).toBe(false);
    expect(c.text).toBe('x');
  });

  it('a failed update keeps the text on finish', async () => {
    const { c, errors, settle } = setup({ failUpdate: true });
    c.input('x');
    await settle();
    c.input('xy');
    expect(await c.finish()).toBe(false);
    expect(errors).toHaveLength(1);
    expect(c.text).toBe('xy');
  });

  it('reports unsaved text after a failed create or update, and retry saves it', async () => {
    const failing = setup({ failCreate: true });
    failing.c.input('hello');
    await failing.settle();
    expect(failing.c.unsaved).toBe(true);
    expect(await failing.c.finish()).toBe(false);

    const ok = setup();
    ok.c.input('hello');
    await ok.settle();
    expect(ok.c.unsaved).toBe(false);
    ok.c.input('hello there');
    expect(ok.c.unsaved).toBe(true);
    await ok.c.saveNow();
    expect(ok.calls.at(-1)).toBe('update:e1:hello there:s1');
    expect(ok.c.unsaved).toBe(false);
  });

  it('remembers which Entry the last finish completed', async () => {
    const { c, settle } = setup();
    c.input('x');
    await settle();
    expect(await c.finish()).toBe(true);
    expect(c.lastFinishedId).toBe('e1');
  });

  it('creates the Entry on the chosen Page', async () => {
    const { c, calls, settle } = setup();
    c.setPageDate('2026-10-15');
    c.input('backfill');
    await settle();
    expect(calls).toEqual(['create:backfill:s1@2026-10-15']);
  });

  it('moves an Entry already created when the chip changes, in order with its saves', async () => {
    const { c, calls, settle } = setup();
    c.input('a');
    await settle();
    c.setPageDate('2026-10-25');
    c.input('ab');
    expect(await c.finish()).toBe(true);
    expect(calls).toEqual(['create:a:s1', 'move:e1:2026-10-25', 'update:e1:ab:s1']);
  });

  it('finishing resets the chip to Today for the next Entry', async () => {
    const { c, calls, settle } = setup();
    c.setPageDate('2026-10-15');
    c.input('a');
    await settle();
    await c.finish();
    expect(c.pageDate).toBeNull();
    c.input('b');
    await settle();
    expect(calls.at(-1)).toBe('create:b:s2');
  });

  it('reports a failed move without losing the text', async () => {
    const { c, errors, settle } = setup({ failMove: true });
    c.input('a');
    await settle();
    c.setPageDate('2026-10-25');
    await settle();
    expect(errors).toHaveLength(1);
    expect(c.text).toBe('a');
  });

  describe('discarding a cleared composer', () => {
    it('finishing blank text discards the Entry already created', async () => {
      const { c, calls, settle } = setup();
      c.input('a');
      await settle();
      c.input('');
      expect(await c.finish()).toBe(true);
      expect(calls).toEqual(['create:a:s1', 'discard:e1']);
      expect(c.lastFinishedId).toBeNull();
      expect(c.phase).toBe('idle');
      expect(c.text).toBe('');
    });

    it('waits while blank, and retyping updates the same Entry', async () => {
      const { c, calls, fire, settle } = setup();
      c.input('a');
      await settle();
      c.input('');
      fire();
      await settle();
      expect(calls).toEqual(['create:a:s1']);
      c.input('b');
      fire();
      await settle();
      expect(calls).toEqual(['create:a:s1', 'update:e1:b:s1']);
      expect(c.entryId).toBe('e1');
    });

    it('discards an Entry still being created when blanked right away', async () => {
      const { c, calls } = setup();
      c.input('a');
      c.input('');
      expect(await c.finish()).toBe(true);
      expect(calls).toEqual(['create:a:s1', 'discard:e1']);
    });

    it('guards a double finish: one discard, the second call is refused', async () => {
      const { c, calls, settle } = setup();
      c.input('a');
      await settle();
      c.input('');
      const first = c.finish();
      expect(c.phase).toBe('finishing');
      expect(await c.finish()).toBe(false);
      expect(await first).toBe(true);
      expect(calls.filter((x) => x.startsWith('discard'))).toEqual(['discard:e1']);
    });

    it('keeps the composer usable when the discard fails', async () => {
      const { c, errors, settle } = setup({ failDiscard: true });
      c.input('a');
      await settle();
      c.input('');
      expect(await c.finish()).toBe(false);
      expect(errors).toHaveLength(1);
      expect(c.phase).toBe('editing');
      expect(c.entryId).toBe('e1');
    });

    it('a blank composer that never made an Entry discards nothing', async () => {
      const { c, calls } = setup();
      c.input('  ');
      expect(await c.finish()).toBe(true);
      expect(calls).toEqual([]);
    });

    it('a new session starts after a discard', async () => {
      const { c, calls, settle } = setup();
      c.input('a');
      await settle();
      c.input('');
      await c.finish();
      expect(c.entryId).toBeNull();
      c.input('b');
      await settle();
      expect(calls.at(-1)).toBe('create:b:s2');
    });
  });

  it('exposes the id of the Entry being written', async () => {
    const { c, settle } = setup();
    expect(c.entryId).toBeNull();
    c.input('a');
    await settle();
    expect(c.entryId).toBe('e1');
  });

  it('is cleared only once a created Entry has blank text', async () => {
    const { c, settle } = setup();
    c.input('   ');
    expect(c.cleared).toBe(false);
    c.input('a');
    await settle();
    expect(c.cleared).toBe(false);
    c.input(' ');
    expect(c.cleared).toBe(true);
    c.input('b');
    expect(c.cleared).toBe(false);
  });
});
