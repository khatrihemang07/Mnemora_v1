import { describe, expect, it } from 'vitest';
import { keyLabel, type ModuleKeyEvent, moduleKeyMatches } from './module-key';

const ev = (code: string, mods: Partial<ModuleKeyEvent> = {}): ModuleKeyEvent => ({
  code,
  metaKey: false,
  ctrlKey: false,
  altKey: false,
  shiftKey: false,
  ...mods,
});

describe('moduleKeyMatches, an Alt claim', () => {
  const claim = { key: 'h' };

  it('matches the physical key whatever character Option produces', () => {
    expect(moduleKeyMatches(ev('KeyH', { altKey: true }), claim, true)).toBe(true);
    expect(moduleKeyMatches(ev('KeyH', { altKey: true }), claim, false)).toBe(true);
  });
  it('needs Alt and no other modifier', () => {
    expect(moduleKeyMatches(ev('KeyH'), claim, true)).toBe(false);
    expect(moduleKeyMatches(ev('KeyH', { altKey: true, metaKey: true }), claim, true)).toBe(false);
    expect(moduleKeyMatches(ev('KeyH', { altKey: true, ctrlKey: true }), claim, false)).toBe(false);
    expect(moduleKeyMatches(ev('KeyH', { altKey: true, shiftKey: true }), claim, true)).toBe(false);
  });
  it('ignores other keys, held-down repeats and IME composition', () => {
    expect(moduleKeyMatches(ev('KeyJ', { altKey: true }), claim, true)).toBe(false);
    expect(moduleKeyMatches(ev('KeyH', { altKey: true, repeat: true }), claim, true)).toBe(false);
    expect(moduleKeyMatches(ev('KeyH', { altKey: true, isComposing: true }), claim, true)).toBe(
      false,
    );
  });
  it('falls back to the character when the platform leaves `code` empty (Android WebView)', () => {
    expect(moduleKeyMatches(ev('', { key: 'h', altKey: true }), claim, false)).toBe(true);
    expect(moduleKeyMatches(ev('', { key: 'H', altKey: true }), claim, false)).toBe(true);
    expect(moduleKeyMatches(ev('', { key: 'j', altKey: true }), claim, false)).toBe(false);
    expect(moduleKeyMatches(ev('', { altKey: true }), claim, false)).toBe(false);
  });
  it('prefers the legacy keyCode when Alt makes the character a dead key (Android Alt+I, Alt+U)', () => {
    const inbox = { key: 'i' };
    expect(moduleKeyMatches(ev('', { key: 'Dead', keyCode: 73, altKey: true }), inbox, false)).toBe(
      true,
    );
    expect(moduleKeyMatches(ev('', { key: 'Dead', keyCode: 85, altKey: true }), inbox, false)).toBe(
      false,
    );
    // 229 is the IME's placeholder, never a key.
    expect(moduleKeyMatches(ev('', { key: 'i', keyCode: 229, altKey: true }), inbox, false)).toBe(
      true,
    );
  });
});

describe('moduleKeyMatches, a primary-modifier claim', () => {
  const claim = { key: ',', mod: 'primary' as const };

  it('is Cmd on a Mac and Ctrl elsewhere', () => {
    expect(moduleKeyMatches(ev('Comma', { metaKey: true }), claim, true)).toBe(true);
    expect(moduleKeyMatches(ev('Comma', { ctrlKey: true }), claim, true)).toBe(false);
    expect(moduleKeyMatches(ev('Comma', { ctrlKey: true }), claim, false)).toBe(true);
    expect(moduleKeyMatches(ev('Comma', { metaKey: true }), claim, false)).toBe(false);
  });
  it('rejects Alt or Shift on top', () => {
    expect(moduleKeyMatches(ev('Comma', { metaKey: true, altKey: true }), claim, true)).toBe(false);
    expect(moduleKeyMatches(ev('Comma', { metaKey: true, shiftKey: true }), claim, true)).toBe(
      false,
    );
  });
});

describe('keyLabel', () => {
  it('writes the Option symbol on a Mac and Alt+ elsewhere', () => {
    expect(keyLabel({ key: 'h' }, true)).toBe('⌥H');
    expect(keyLabel({ key: 'h' }, false)).toBe('Alt+H');
  });
  it('writes the primary modifier as Cmd or Ctrl', () => {
    expect(keyLabel({ key: ',', mod: 'primary' }, true)).toBe('⌘,');
    expect(keyLabel({ key: ',', mod: 'primary' }, false)).toBe('Ctrl+,');
  });
});
