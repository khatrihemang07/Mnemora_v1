import { describe, expect, it, vi } from 'vitest';

const toast = vi.hoisted(() => ({ notify: vi.fn() }));
vi.mock('../ui/toast', () => toast);

import { ATTACHMENT_MAX_BYTES, type StagedFile } from '../ipc/bindings';
import { IpcError } from '../ipc/unwrap';
import { importErrorText, OVER_LIMIT, type PendingDeps, PendingFiles } from './pending.svelte';

const staged = (name: string, sha = name.padEnd(64, '0')): StagedFile => ({
  sha256: sha,
  name,
  mime: 'image/png',
  size: 5,
  width: 1,
  height: 1,
  thumb: true,
});

function setup(over: Partial<PendingDeps> = {}) {
  const deps: PendingDeps = {
    importFile: vi.fn(async (f: File) => staged(f.name)),
    importPath: vi.fn(async (p: string) => staged(p)),
    pick: vi.fn(async () => []),
    makePreview: vi.fn((f: File) => `blob:${f.name}`),
    freePreview: vi.fn(),
    ...over,
  };
  return { deps, pending: new PendingFiles(deps) };
}

const file = (name: string, size = 5) => ({
  kind: 'file' as const,
  file: new File([new Uint8Array(size)], name, { type: 'image/png' }),
});

describe('PendingFiles', () => {
  it('shows a chip while the file is read, then holds the staged file', async () => {
    const { pending } = setup();
    pending.add([file('a.png')]);
    expect(pending.items[0]).toMatchObject({
      name: 'a.png',
      state: 'importing',
      preview: 'blob:a.png',
    });
    expect(pending.busy).toBe(true);
    expect(pending.hasFiles).toBe(true);
    expect(pending.ready).toEqual([]);
    await pending.settled();
    expect(pending.busy).toBe(false);
    expect(pending.ready.map((f) => f.name)).toEqual(['a.png']);
  });

  it('refuses a file over 25 MB at once, shows why, and does not send it', async () => {
    const { pending, deps } = setup();
    pending.add([
      { kind: 'path', path: '/big.bin', name: 'big.bin', size: ATTACHMENT_MAX_BYTES + 1 },
    ]);
    expect(pending.items[0]).toMatchObject({ state: 'error', error: OVER_LIMIT });
    expect(deps.importPath).not.toHaveBeenCalled();
    expect(pending.ready).toEqual([]);
    expect(pending.hasFiles).toBe(false);
    expect(pending.hasErrors).toBe(true);
  });

  it('allows exactly 25 MB', async () => {
    const { pending, deps } = setup();
    pending.add([{ kind: 'path', path: '/ok.bin', name: 'ok.bin', size: ATTACHMENT_MAX_BYTES }]);
    await pending.settled();
    expect(deps.importPath).toHaveBeenCalledWith('/ok.bin');
    expect(pending.ready).toHaveLength(1);
  });

  it("shows Rust's reason when the import fails, and the others still go", async () => {
    const { pending } = setup({
      importFile: vi.fn(async (f: File) => {
        if (f.name === 'bad.png')
          throw new IpcError({ code: 'validation', message: 'Nope', details: null });
        return staged(f.name);
      }),
    });
    pending.add([file('bad.png'), file('good.png')]);
    await pending.settled();
    expect(pending.items.map((i) => [i.name, i.state, i.error])).toEqual([
      ['bad.png', 'error', 'Nope'],
      ['good.png', 'ready', null],
    ]);
    expect(pending.ready.map((f) => f.name)).toEqual(['good.png']);
  });

  it('drops a duplicate of a file already listed, so the same screenshot twice is one', async () => {
    const { pending } = setup({ importFile: vi.fn(async () => staged('one.png', 'f'.repeat(64))) });
    pending.add([file('a.png')]);
    await pending.settled();
    pending.add([file('b.png')]);
    await pending.settled();
    expect(pending.items).toHaveLength(1);
  });

  it('removes and clears chips, freeing their previews', async () => {
    const { pending, deps } = setup();
    pending.add([file('a.png'), file('b.png')]);
    await pending.settled();
    pending.remove(pending.items[0]?.key ?? '');
    expect(pending.items.map((i) => i.name)).toEqual(['b.png']);
    pending.clear();
    expect(pending.items).toEqual([]);
    expect(deps.freePreview).toHaveBeenCalledTimes(2);
  });

  it('takes copied files back by hash, with no upload', () => {
    const { pending, deps } = setup();
    const sha = 'ab'.repeat(32);
    const copied = {
      sha256: sha,
      name: 'x.png',
      mime: 'image/png',
      size: 9,
      width: null,
      height: null,
      thumb: true,
    };
    pending.addCopied([copied, copied]);
    expect(pending.ready).toHaveLength(1);
    expect(pending.ready[0]?.sha256).toBe(sha);
    expect(deps.importFile).not.toHaveBeenCalled();
  });

  it('keeps a chip that could not be sent as an error, and no longer offers it as ready', async () => {
    const { pending } = setup();
    pending.add([file('a.png'), file('b.png')]);
    await pending.settled();
    const [a] = pending.readyItems;
    pending.fail([a?.key ?? ''], "Couldn't attach the file");
    expect(pending.items.map((i) => [i.name, i.state, i.error])).toEqual([
      ['a.png', 'error', "Couldn't attach the file"],
      ['b.png', 'ready', null],
    ]);
    expect(pending.ready.map((f) => f.name)).toEqual(['b.png']);
    expect(pending.hasErrors).toBe(true);
  });

  it('adds what the picker returns', async () => {
    const { pending } = setup({ pick: vi.fn(async () => [file('p.png')]) });
    await pending.pick('photos');
    await pending.settled();
    expect(pending.ready.map((f) => f.name)).toEqual(['p.png']);
  });
});

describe('importErrorText', () => {
  it('maps Rust’s too_large to the chip’s words', () => {
    expect(
      importErrorText(new IpcError({ code: 'validation', message: 'x', details: 'too_large' })),
    ).toBe(OVER_LIMIT);
    expect(importErrorText(new Error('boom'))).toBe("Couldn't add this file");
  });
});

describe('the same bytes twice', () => {
  it('says "Already attached" and keeps one chip', async () => {
    toast.notify.mockClear();
    const { pending } = setup({ importFile: vi.fn(async () => staged('a.png', 'f'.repeat(64))) });
    pending.add([file('a.png')]);
    await pending.settled();
    pending.add([file('copy-of-a.png')]);
    await pending.settled();
    expect(pending.items).toHaveLength(1);
    expect(toast.notify).toHaveBeenCalledWith('Already attached');
  });

  it('says it for a copied Comment’s file that is already listed', () => {
    toast.notify.mockClear();
    const { pending } = setup();
    const copied = {
      sha256: 'ab'.repeat(32),
      name: 'x.png',
      mime: 'image/png',
      size: 9,
      width: null,
      height: null,
      thumb: true,
    };
    pending.addCopied([copied]);
    pending.addCopied([copied]);
    expect(pending.items).toHaveLength(1);
    expect(toast.notify).toHaveBeenCalledWith('Already attached');
  });
});
