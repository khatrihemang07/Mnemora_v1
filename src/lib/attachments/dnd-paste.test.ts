import { beforeEach, describe, expect, it, vi } from 'vitest';
import { notify } from '../ui/toast';
import type { FileSource } from './adapter';
import { addNonEmpty, pasteClipboardFiles, pasteFilesOnAndroid, UNREADABLE_COPY } from './dnd';
import type { PendingFiles } from './pending.svelte';

vi.mock('../ui/toast', () => ({ notify: vi.fn() }));
beforeEach(() => vi.mocked(notify).mockClear());

const file = (bytes: number): FileSource => ({
  kind: 'file',
  file: new File([new Uint8Array(bytes)], 'image.png', { type: 'image/png' }),
});
const path: FileSource = { kind: 'path', path: '/cache/attach-in/a.png', name: 'a.png', size: 4 };
const sink = () => {
  const add = vi.fn();
  return { add, pending: { add } as unknown as PendingFiles };
};

describe('pasteFilesOnAndroid', () => {
  it('goes native when the webview File is empty', async () => {
    const { add, pending } = sink();
    await pasteFilesOnAndroid(pending, [file(0)], async () => ({ files: [path] }));
    expect(add).toHaveBeenCalledWith([path]);
  });
  it('falls back to non-empty webview bytes when native finds nothing', async () => {
    const { add, pending } = sink();
    const web = file(3);
    await pasteFilesOnAndroid(pending, [web], async () => ({ files: [] }));
    expect(add).toHaveBeenCalledWith([web]);
  });
  it('never imports a 0-byte File', async () => {
    const { add, pending } = sink();
    await pasteFilesOnAndroid(pending, [file(0)], async () => {
      throw new Error('no');
    });
    expect(add).not.toHaveBeenCalled();
  });
});

const unreadable = async () => ({ files: [], reason: 'unreadable' as const });

describe('an unreadable copied file', () => {
  it('toasts once on a paste the page took over, and adds nothing', async () => {
    const { add, pending } = sink();
    await pasteFilesOnAndroid(pending, [file(0)], unreadable);
    expect(add).not.toHaveBeenCalled();
    expect(notify).toHaveBeenCalledExactlyOnceWith(UNREADABLE_COPY);
  });
  it('still uses webview bytes, with no toast', async () => {
    const { add, pending } = sink();
    const web = file(3);
    await pasteFilesOnAndroid(pending, [web], unreadable);
    expect(add).toHaveBeenCalledWith([web]);
    expect(notify).not.toHaveBeenCalled();
  });
  it('toasts on a long-press Paste and still puts the text back', async () => {
    const { add, pending } = sink();
    const restore = vi.fn();
    await pasteClipboardFiles(pending, restore, unreadable);
    expect(add).not.toHaveBeenCalled();
    expect(notify).toHaveBeenCalledExactlyOnceWith(UNREADABLE_COPY);
    expect(restore).toHaveBeenCalledOnce();
  });
  it('says nothing when the clipboard simply held no files', async () => {
    const { pending } = sink();
    await pasteClipboardFiles(pending, vi.fn(), async () => ({ files: [] }));
    expect(notify).not.toHaveBeenCalled();
  });
});

describe('pasteClipboardFiles', () => {
  it('attaches what the phone finds and puts nothing back', async () => {
    const { add, pending } = sink();
    const restore = vi.fn();
    await pasteClipboardFiles(pending, restore, async () => ({ files: [path] }));
    expect(add).toHaveBeenCalledWith([path]);
    expect(restore).not.toHaveBeenCalled();
  });
  it('puts the text back when the phone finds no file', async () => {
    const { add, pending } = sink();
    const restore = vi.fn();
    await pasteClipboardFiles(pending, restore, async () => ({ files: [] }));
    expect(add).not.toHaveBeenCalled();
    expect(restore).toHaveBeenCalledOnce();
  });
  it('puts the text back when reading the clipboard fails', async () => {
    const { pending } = sink();
    const restore = vi.fn();
    await pasteClipboardFiles(pending, restore, async () => {
      throw new Error('refused');
    });
    expect(restore).toHaveBeenCalledOnce();
  });
});

describe('addNonEmpty (desktop)', () => {
  it('imports a non-empty File by bytes and drops an empty one', () => {
    const { add, pending } = sink();
    const web = file(5);
    addNonEmpty(pending, [web, file(0)]);
    expect(add).toHaveBeenCalledWith([web]);
  });
});
