import { describe, expect, it, vi } from 'vitest';
import type { FileSource } from './adapter';
import { addNonEmpty, pasteFilesOnAndroid } from './dnd';
import type { PendingFiles } from './pending.svelte';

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
    await pasteFilesOnAndroid(pending, [file(0)], async () => [path]);
    expect(add).toHaveBeenCalledWith([path]);
  });
  it('falls back to non-empty webview bytes when native finds nothing', async () => {
    const { add, pending } = sink();
    const web = file(3);
    await pasteFilesOnAndroid(pending, [web], async () => []);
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

describe('addNonEmpty (desktop)', () => {
  it('imports a non-empty File by bytes and drops an empty one', () => {
    const { add, pending } = sink();
    const web = file(5);
    addNonEmpty(pending, [web, file(0)]);
    expect(add).toHaveBeenCalledWith([web]);
  });
});
