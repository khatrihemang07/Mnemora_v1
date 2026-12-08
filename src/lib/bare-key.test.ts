import { describe, expect, it } from 'vitest';
import {
  type BareKeyEvent,
  bareKeyFires,
  CHORD_MS,
  chordPrefix,
  isTypingTarget,
  overlayOpenIn,
  rememberKey,
} from './bare-key';

const press = (over: Partial<BareKeyEvent> = {}): BareKeyEvent => ({
  key: 'q',
  metaKey: false,
  ctrlKey: false,
  altKey: false,
  shiftKey: false,
  ...over,
});

/** An element that matches the selectors of the kinds it is inside. */
const inside = (...tags: string[]) => ({
  closest: (selector: string) =>
    tags.some((t) => selector.split(',').some((s) => s.trim().startsWith(t))) ? {} : null,
});

const free = { target: inside(), overlayOpen: false };

describe('Escape as a bare key (closing a side panel)', () => {
  const esc = press({ key: 'Escape' });

  it('fires on the page and not while text is typed, a dialog or menu is open, or another handler took it', () => {
    expect(bareKeyFires(esc, 'Escape', free)).toBe(true);
    expect(bareKeyFires(esc, 'Escape', { target: inside('input'), overlayOpen: false })).toBe(
      false,
    );
    expect(bareKeyFires(esc, 'Escape', { ...free, overlayOpen: true })).toBe(false);
    expect(bareKeyFires({ ...esc, defaultPrevented: true }, 'Escape', free)).toBe(false);
  });
});

describe('a bare key', () => {
  it('fires on the page, in either case', () => {
    expect(bareKeyFires(press(), 'q', free)).toBe(true);
    expect(bareKeyFires(press({ key: 'Q' }), 'q', free)).toBe(true);
    expect(bareKeyFires(press(), 'Q', free)).toBe(true);
  });

  it('is only its own key', () => {
    expect(bareKeyFires(press({ key: 'w' }), 'q', free)).toBe(false);
    expect(bareKeyFires(press({ key: 'Enter' }), 'q', free)).toBe(false);
  });

  it('never fires with a modifier held', () => {
    for (const mod of ['metaKey', 'ctrlKey', 'altKey', 'shiftKey'] as const) {
      expect(bareKeyFires(press({ [mod]: true }), 'q', free), mod).toBe(false);
    }
  });

  it('never fires while someone is typing', () => {
    for (const field of ['input', 'textarea', 'select', '[contenteditable', '[role="textbox"]']) {
      expect(bareKeyFires(press(), 'q', { target: inside(field), overlayOpen: false }), field).toBe(
        false,
      );
    }
  });

  it('never fires with a dialog or menu open', () => {
    expect(bareKeyFires(press(), 'q', { target: inside(), overlayOpen: true })).toBe(false);
  });

  it('takes Shift only for "?", which is typed with it', () => {
    expect(bareKeyFires(press({ key: '?', shiftKey: true }), '?', free)).toBe(true);
    expect(bareKeyFires(press({ key: '?' }), '?', free)).toBe(true);
    expect(bareKeyFires(press({ key: 'Q', shiftKey: true }), 'q', free)).toBe(false);
  });

  it('ignores held-down repeats, composition and keys already handled', () => {
    expect(bareKeyFires(press({ repeat: true }), 'q', free)).toBe(false);
    expect(bareKeyFires(press({ isComposing: true }), 'q', free)).toBe(false);
    expect(bareKeyFires(press({ defaultPrevented: true }), 'q', free)).toBe(false);
  });

  it('fires when the target is not an element at all', () => {
    expect(bareKeyFires(press(), 'q', { target: null, overlayOpen: false })).toBe(true);
    expect(isTypingTarget({} as EventTarget)).toBe(false);
  });
});

describe('overlayOpenIn', () => {
  it('sees a dialog, alert dialog, menu or listbox', () => {
    for (const role of ['dialog', 'alertdialog', 'menu', 'listbox']) {
      const doc = {
        querySelector: (s: string) => (s.includes(`[role="${role}"]`) ? {} : null),
      };
      expect(overlayOpenIn(doc), role).toBe(true);
    }
    // Bits' popover panel carries no role: its open content marker counts.
    expect(
      overlayOpenIn({
        querySelector: (s: string) =>
          s.includes('[data-popover-content][data-state="open"]') ? {} : null,
      }),
    ).toBe(true);
    expect(overlayOpenIn({ querySelector: () => null })).toBe(false);
  });

  it('does not count an inline listbox (data-inline-list), but still counts a plain one', () => {
    // A fake page: the selector decides whether each listbox is matched.
    const page = (inline: boolean) => ({
      querySelector: (s: string) => {
        if (!s.includes('[role="listbox"]')) return null;
        const skipsInline = s.includes('[role="listbox"]:not([data-inline-list])');
        return inline && skipsInline ? null : {};
      },
    });
    expect(overlayOpenIn(page(true))).toBe(false);
    expect(overlayOpenIn(page(false))).toBe(true);
  });
});

describe('a chord', () => {
  it('remembers a bare key and what it was, so the next key can look back', () => {
    expect(rememberKey(press({ key: 'G' }), free, 1000)).toEqual({ key: 'g', at: 1000 });
  });

  it('remembers nothing for a modified key, a key in a field, one under a dialog, or a named key', () => {
    expect(rememberKey(press({ key: 'g', metaKey: true }), free, 0)).toBeNull();
    expect(
      rememberKey(press({ key: 'g' }), { target: inside('input'), overlayOpen: false }, 0),
    ).toBeNull();
    expect(rememberKey(press({ key: 'g' }), { target: inside(), overlayOpen: true }, 0)).toBeNull();
    expect(rememberKey(press({ key: 'Escape' }), free, 0)).toBeNull();
    expect(rememberKey(press({ key: 'g', repeat: true }), free, 0)).toBeNull();
  });

  it('offers the key before only while it is fresh', () => {
    const g = { key: 'g', at: 1000 };
    expect(chordPrefix(g, 1000 + CHORD_MS)).toBe('g');
    expect(chordPrefix(g, 1001 + CHORD_MS)).toBeNull();
    expect(chordPrefix(null, 1000)).toBeNull();
  });
});
