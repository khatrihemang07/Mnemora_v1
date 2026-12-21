import { beforeEach, describe, expect, it, vi } from 'vitest';
import { ATTACHMENT_MAX_BYTES, type Attachment } from '../ipc/bindings';
import { web } from './adapter';
import { type AttachmentsBridge, createAndroidAdapter, sourcesOf } from './android';
import { collectShare, parseShare, shareInbox } from './share.svelte';

const file = { sha256: 'ab'.repeat(32), name: 'x.png', mime: 'image/png' } as Attachment;

/** A bridge whose every screen answers at once with `answer`, as Kotlin does through the page. */
function bridgeAnswering(answer: (id: number) => { ok: boolean; data: string; reason?: string }) {
  const reply = (id: number) => {
    queueMicrotask(() => globalThis.window.__mnemoraAttachResult?.(id, JSON.stringify(answer(id))));
  };
  const bridge = {
    pick: vi.fn((id: number) => reply(id)),
    readClipboard: vi.fn((id: number) => reply(id)),
    open: vi.fn((id: number) => reply(id)),
    copy: vi.fn((id: number) => reply(id)),
    share: vi.fn((id: number) => reply(id)),
    save: vi.fn((id: number) => reply(id)),
    takeShare: vi.fn(() => ''),
    discard: vi.fn(),
  } satisfies AttachmentsBridge;
  return bridge;
}

beforeEach(() => {
  vi.stubGlobal('window', {});
});

describe('the Android adapter, reading the clipboard', () => {
  it('passes on the reason when Kotlin found files and none were readable', async () => {
    const bridge = bridgeAnswering(() => ({ ok: true, data: '[]', reason: 'unreadable' }));
    const adapter = createAndroidAdapter(web, bridge);
    expect(await adapter.readClipboardFiles()).toEqual({ files: [], reason: 'unreadable' });
  });
  it('gives no reason when the clipboard held no files', async () => {
    const bridge = bridgeAnswering(() => ({ ok: true, data: '[]' }));
    const adapter = createAndroidAdapter(web, bridge);
    expect(await adapter.readClipboardFiles()).toEqual({ files: [] });
  });
});

describe('the Android adapter', () => {
  it('turns the picked copies into path sources', async () => {
    const list = JSON.stringify([{ path: '/c/a.jpg', name: 'a.jpg', size: 12 }]);
    const bridge = bridgeAnswering(() => ({ ok: true, data: list }));
    const adapter = createAndroidAdapter(web, bridge);
    expect(await adapter.pickFiles('photos')).toEqual([
      { kind: 'path', path: '/c/a.jpg', name: 'a.jpg', size: 12 },
    ]);
    expect(bridge.pick).toHaveBeenCalledWith(expect.any(Number), 'photos', ATTACHMENT_MAX_BYTES);
  });

  it('opens a stored file through Kotlin by its hash, never a path', async () => {
    const bridge = bridgeAnswering(() => ({ ok: true, data: '' }));
    const adapter = createAndroidAdapter(web, bridge);
    await adapter.openAttachment?.(file);
    expect(bridge.open).toHaveBeenCalledWith(
      expect.any(Number),
      'ab'.repeat(32),
      'x.png',
      'image/png',
    );
  });

  it('says what Kotlin says when a file has not arrived', async () => {
    const bridge = bridgeAnswering(() => ({
      ok: false,
      data: 'The file is not on this phone yet',
    }));
    const adapter = createAndroidAdapter(web, bridge);
    await expect(adapter.openAttachment?.(file)).rejects.toThrow('not on this phone');
  });

  it('treats a closed Save to… screen as no error, and a real failure as one', async () => {
    const cancelled = bridgeAnswering(() => ({ ok: false, data: 'cancelled' }));
    await expect(
      createAndroidAdapter(web, cancelled).saveAttachment(file),
    ).resolves.toBeUndefined();
    const failed = bridgeAnswering(() => ({ ok: false, data: 'No app can open this file' }));
    await expect(createAndroidAdapter(web, failed).shareAttachment(file)).rejects.toThrow(
      'No app can open',
    );
  });

  it('asks Kotlin to delete a copy once imported, and ignores an empty path', () => {
    const bridge = bridgeAnswering(() => ({ ok: true, data: '' }));
    const adapter = createAndroidAdapter(web, bridge);
    adapter.discardPicked?.('/c/a.jpg');
    adapter.discardPicked?.('');
    expect(bridge.discard).toHaveBeenCalledTimes(1);
  });

  it('reads nothing from a list it cannot parse', () => {
    expect(sourcesOf('nope')).toEqual([]);
  });
});

describe('a share from another app', () => {
  beforeEach(() => {
    shareInbox.take();
  });

  it('reads the text and the copied files', () => {
    const raw = JSON.stringify({
      text: 'hello',
      files: [{ path: '/c/a.png', name: 'a.png', size: 3 }],
    });
    expect(parseShare(raw)).toEqual({
      text: 'hello',
      files: [{ kind: 'path', path: '/c/a.png', name: 'a.png', size: 3 }],
    });
    expect(parseShare('')).toBeNull();
    expect(parseShare('{')).toBeNull();
  });

  it('opens the Journal once per share and holds what came', () => {
    const open = vi.fn();
    const take = vi.fn(() =>
      JSON.stringify({ text: '', files: [{ path: '/c/a', name: 'a', size: 1 }] }),
    );
    expect(collectShare({ take, open, inbox: shareInbox })).toBe(true);
    expect(open).toHaveBeenCalledTimes(1);
    expect(shareInbox.take()?.files).toHaveLength(1);
    expect(collectShare({ take: () => '', open, inbox: shareInbox })).toBe(false);
    expect(open).toHaveBeenCalledTimes(1);
  });

  it('keeps an earlier share that was not taken yet', () => {
    shareInbox.put({ text: 'a', files: [] });
    shareInbox.put({ text: 'b', files: [{ kind: 'path', path: '/x', name: 'x', size: 1 }] });
    expect(shareInbox.take()).toEqual({
      text: 'a\nb',
      files: [{ kind: 'path', path: '/x', name: 'x', size: 1 }],
    });
  });
});
