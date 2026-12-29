import { describe, expect, it } from 'vitest';
import { Composer } from './composer';

function setup(opts: { failDrop?: boolean } = {}) {
  const calls: string[] = [];
  const errors: unknown[] = [];
  let sessions = 0;
  const c = new Composer({
    create: async (text, session, pageDate) => {
      calls.push(`create:${text}:${session}${pageDate ? `@${pageDate}` : ''}`);
      return { id: `e${calls.length}` };
    },
    update: async (id, text) => {
      calls.push(`update:${id}:${text}`);
    },
    attach: async () => ({ id: 'x' }),
    move: async () => {},
    discard: async (id) => {
      calls.push(`discard:${id}`);
    },
    drop: async (id) => {
      calls.push(`drop:${id}`);
      if (opts.failDrop) throw new Error('nope');
    },
    setTimer: () => () => {},
    newSessionId: () => `s${++sessions}`,
    onError: (e) => errors.push(e),
  });
  return { c, calls, errors };
}

const flush = () => new Promise((r) => setTimeout(r, 0));

describe('Composer.release (a picked task takes the text)', () => {
  it('quietly removes the Entry already created from the text and hands the text over', async () => {
    const { c, calls } = setup();
    c.input('half');
    await flush();
    const text = await c.release();
    expect(text).toBe('half');
    expect(calls).toContain('drop:e1');
    expect(calls).not.toContain('discard:e1');
    expect(c.entryId).toBeNull();
    expect(c.phase).toBe('idle');
    expect(c.text).toBe('');
  });

  it('drops the Entry only after its pending create has run, and hands over the latest text', async () => {
    const { c, calls } = setup();
    c.input('a');
    c.input('ab');
    expect(await c.release()).toBe('ab');
    expect(calls).toEqual(['create:a:s1', 'drop:e1']);
  });

  it('with no Entry yet it removes nothing', async () => {
    const { c, calls } = setup();
    expect(await c.release()).toBe('');
    expect(calls).toEqual([]);
  });

  it('cancelling afterwards turns the text back into a Journal line on a new Entry', async () => {
    const { c, calls } = setup();
    c.input('kept');
    await c.release();
    c.input('kept');
    await flush();
    expect(calls.filter((x) => x.startsWith('create:'))).toEqual([
      'create:kept:s1',
      'create:kept:s2',
    ]);
    expect(c.entryId).not.toBe('e1');
  });

  it('a failed drop keeps the Entry and the text, reports, and writes again on the next edit', async () => {
    const { c, errors } = setup({ failDrop: true });
    c.input('still here');
    await flush();
    expect(await c.release()).toBeNull();
    expect(errors).toHaveLength(1);
    expect(c.entryId).toBe('e1');
    expect(c.phase).toBe('editing');
    expect(c.text).toBe('still here');
  });

  it('keeps the chosen Page for the next Entry', async () => {
    const { c, calls } = setup();
    c.setPageDate('2026-12-01');
    await c.release();
    c.input('later');
    await flush();
    expect(calls).toContain('create:later:s2@2026-12-01');
  });
});
