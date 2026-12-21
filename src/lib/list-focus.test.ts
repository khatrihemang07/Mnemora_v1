import { describe, expect, it } from 'vitest';
import { enterListKey, nothingFocused, strandedInChrome, walkStep } from './list-focus';

const press = (key: string, extra: Record<string, unknown> = {}) => ({
  key,
  code: key,
  altKey: false,
  ctrlKey: false,
  metaKey: false,
  shiftKey: false,
  ...extra,
});
const bare = { nothingFocused: true, overlayOpen: false, phone: false };

describe('nothingFocused', () => {
  it('is true for the body and for no element', () => {
    const body = {};
    expect(nothingFocused(body, body)).toBe(true);
    expect(nothingFocused(null, body)).toBe(true);
    expect(nothingFocused({}, body)).toBe(false);
  });
});

describe('enterListKey', () => {
  it('turns ↑ and ↓ into entering the list when nothing has focus', () => {
    expect(enterListKey(press('ArrowDown'), bare)).toBe('down');
    expect(enterListKey(press('ArrowUp'), bare)).toBe('up');
  });

  it('does nothing when something has focus, a menu or Dialog is open, or on a phone', () => {
    expect(enterListKey(press('ArrowDown'), { ...bare, nothingFocused: false })).toBeNull();
    expect(enterListKey(press('ArrowDown'), { ...bare, overlayOpen: true })).toBeNull();
    expect(enterListKey(press('ArrowDown'), { ...bare, phone: true })).toBeNull();
  });

  it('ignores other keys, modifiers, a key another handler took and composing', () => {
    expect(enterListKey(press('ArrowLeft'), bare)).toBeNull();
    expect(enterListKey(press('ArrowDown', { shiftKey: true }), bare)).toBeNull();
    expect(enterListKey(press('ArrowDown', { metaKey: true }), bare)).toBeNull();
    expect(enterListKey(press('ArrowDown', { defaultPrevented: true }), bare)).toBeNull();
    expect(enterListKey(press('ArrowDown', { isComposing: true }), bare)).toBeNull();
  });
});

describe('walkStep', () => {
  it('steps to the neighbour', () => {
    expect(walkStep(3, 1, 'down')).toEqual({ to: 2 });
    expect(walkStep(3, 1, 'up')).toEqual({ to: 0 });
  });

  it('reports the edge it ran into', () => {
    expect(walkStep(3, 2, 'down')).toEqual({ edge: 'end' });
    expect(walkStep(3, 0, 'up')).toEqual({ edge: 'start' });
  });

  it('enters from nowhere at the near end', () => {
    expect(walkStep(3, -1, 'down')).toEqual({ to: 0 });
    expect(walkStep(3, -1, 'up')).toEqual({ to: 2 });
  });

  it('has nowhere to go in an empty list', () => {
    expect(walkStep(0, -1, 'down')).toBeNull();
  });
});

describe('nothingFocused with a main region', () => {
  it('counts the focused main region as nothing', () => {
    const main = {};
    expect(nothingFocused(main, {}, main)).toBe(true);
    expect(nothingFocused({}, {}, main)).toBe(false);
  });
});

describe('strandedInChrome', () => {
  const body = {};
  const inside = { isConnected: true };
  const main = { contains: (n: unknown) => n === inside };
  it('is false with nothing focused or inside main', () => {
    expect(strandedInChrome(null, body, main)).toBe(false);
    expect(strandedInChrome(body as never, body, main)).toBe(false);
    expect(strandedInChrome(inside, body, main)).toBe(false);
  });
  it('is true on the sidebar or a removed element', () => {
    expect(strandedInChrome({ isConnected: true }, body, main)).toBe(true);
    expect(strandedInChrome({ isConnected: false }, body, main)).toBe(true);
  });
  it('is false inside an overlay, which sits outside main (⌥Q opens the floating Quick add)', () => {
    const overlay = '[role="dialog"]';
    const inDialog = { isConnected: true, closest: (s: string) => (s === overlay ? {} : null) };
    const sidebar = { isConnected: true, closest: () => null };
    expect(strandedInChrome(inDialog, body, main, overlay)).toBe(false);
    expect(strandedInChrome(sidebar, body, main, overlay)).toBe(true);
  });
});
