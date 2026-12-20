import { beforeEach, describe, expect, it, vi } from 'vitest';

const m = vi.hoisted(() => ({ invoke: vi.fn(), base64: vi.fn() }));
vi.mock('@tauri-apps/api/core', () => ({ invoke: m.invoke }));
vi.mock('./bindings', () => ({ commands: { attachmentImportBase64: m.base64 } }));

import { attachmentImportBytes, carriesRawBody, toBase64 } from './import-bytes';

const staged = { sha256: 'a'.repeat(64) };
beforeEach(() => {
  m.invoke.mockReset().mockResolvedValue(staged);
  m.base64.mockReset().mockResolvedValue({ status: 'ok', data: staged });
});

describe('attachmentImportBytes', () => {
  it('sends the raw body with percent-encoded headers on desktop', async () => {
    const bytes = new Uint8Array([1, 2, 3]);
    const r = await attachmentImportBytes('café.png', 'image/png', bytes, 'macos');
    expect(r).toEqual({ status: 'ok', data: staged });
    expect(m.invoke).toHaveBeenCalledWith('attachment_import_bytes', bytes, {
      headers: { 'x-name': 'caf%C3%A9.png', 'x-mime': 'image%2Fpng' },
    });
    expect(m.base64).not.toHaveBeenCalled();
  });

  it('sends base64 on Android, where the raw body does not arrive', async () => {
    await attachmentImportBytes('image.png', null, new Uint8Array([104, 105]), 'android');
    expect(m.base64).toHaveBeenCalledWith('image.png', null, 'aGk=');
    expect(m.invoke).not.toHaveBeenCalled();
  });

  it('decides by platform in one place', () => {
    expect(carriesRawBody('android')).toBe(false);
    for (const os of ['macos', 'windows', 'linux', 'ios', 'web'] as const)
      expect(carriesRawBody(os)).toBe(true);
  });
});

describe('toBase64', () => {
  it('handles a body bigger than one slice', () => {
    const big = new Uint8Array(100_000).fill(65);
    expect(atob(toBase64(big))).toBe('A'.repeat(100_000));
  });
});
