import { describe, expect, it } from 'vitest';
import { isSaveKey } from './save-key';

const ev = (init: Partial<Parameters<typeof isSaveKey>[0]> = {}) => ({
  key: 's',
  code: 'KeyS',
  altKey: false,
  ctrlKey: false,
  metaKey: false,
  shiftKey: false,
  ...init,
});
const dirty = { mac: true, dirty: true, saving: false };

describe('isSaveKey', () => {
  it('is ⌘S on the Mac and Ctrl+S elsewhere', () => {
    expect(isSaveKey(ev({ metaKey: true }), dirty)).toBe(true);
    expect(isSaveKey(ev({ ctrlKey: true }), { ...dirty, mac: false })).toBe(true);
    expect(isSaveKey(ev({ ctrlKey: true }), dirty)).toBe(false);
    expect(isSaveKey(ev({ metaKey: true }), { ...dirty, mac: false })).toBe(false);
  });

  it('does nothing without unsaved changes or while saving', () => {
    expect(isSaveKey(ev({ metaKey: true }), { ...dirty, dirty: false })).toBe(false);
    expect(isSaveKey(ev({ metaKey: true }), { ...dirty, saving: true })).toBe(false);
  });

  it('leaves ⌘⇧S, ⌘⌥S, a bare S and a handled key alone', () => {
    expect(isSaveKey(ev({ metaKey: true, shiftKey: true }), dirty)).toBe(false);
    expect(isSaveKey(ev({ metaKey: true, altKey: true }), dirty)).toBe(false);
    expect(isSaveKey(ev(), dirty)).toBe(false);
    expect(isSaveKey(ev({ metaKey: true, defaultPrevented: true }), dirty)).toBe(false);
  });
});
