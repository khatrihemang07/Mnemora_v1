import { describe, expect, it } from 'vitest';
import { isPlainArrow, isRowMenuKey, pickTabStop, reorderKey, stepStop } from './row-keys';

const key = (init: Partial<KeyboardEvent> & { key: string }) => ({
  code: '',
  altKey: false,
  ctrlKey: false,
  metaKey: false,
  shiftKey: false,
  ...init,
});

describe('isRowMenuKey', () => {
  it('takes ⌥↵ by code, so the dead key macOS makes of ⌥ does not matter', () => {
    expect(isRowMenuKey(key({ key: 'Enter', code: 'Enter', altKey: true }))).toBe(true);
    expect(isRowMenuKey(key({ key: 'Enter', code: 'NumpadEnter', altKey: true }))).toBe(true);
    expect(isRowMenuKey(key({ key: 'Unidentified', code: 'Enter', altKey: true }))).toBe(true);
  });

  it('takes ⇧F10 and the ContextMenu key', () => {
    expect(isRowMenuKey(key({ key: 'F10', shiftKey: true }))).toBe(true);
    expect(isRowMenuKey(key({ key: 'ContextMenu' }))).toBe(true);
  });

  it('leaves plain ↵, a bare F10 and other chords alone', () => {
    expect(isRowMenuKey(key({ key: 'Enter', code: 'Enter' }))).toBe(false);
    expect(isRowMenuKey(key({ key: 'Enter', code: 'Enter', altKey: true, shiftKey: true }))).toBe(
      false,
    );
    expect(isRowMenuKey(key({ key: 'Enter', code: 'Enter', altKey: true, metaKey: true }))).toBe(
      false,
    );
    expect(isRowMenuKey(key({ key: 'F10' }))).toBe(false);
    expect(isRowMenuKey(key({ key: 'F10', shiftKey: true, ctrlKey: true }))).toBe(false);
  });
});

describe('isPlainArrow', () => {
  it('is an unmodified ↑ or ↓', () => {
    expect(isPlainArrow(key({ key: 'ArrowUp' }))).toBe('up');
    expect(isPlainArrow(key({ key: 'ArrowDown' }))).toBe('down');
    expect(isPlainArrow(key({ key: 'ArrowDown', shiftKey: true }))).toBeNull();
    expect(isPlainArrow(key({ key: 'ArrowUp', altKey: true }))).toBeNull();
    expect(isPlainArrow(key({ key: 'ArrowLeft' }))).toBeNull();
  });
});

describe('stepStop', () => {
  it('Tab steps forward through the row stops and leaves after the last', () => {
    expect(stepStop(3, 0, false)).toBe(1);
    expect(stepStop(3, 1, false)).toBe(2);
    expect(stepStop(3, 2, false)).toBeNull();
  });

  it('⇧Tab mirrors it and leaves before the first', () => {
    expect(stepStop(3, 2, true)).toBe(1);
    expect(stepStop(3, 1, true)).toBe(0);
    expect(stepStop(3, 0, true)).toBeNull();
  });

  it('leaves when the focus is not one of the stops', () => {
    expect(stepStop(3, -1, false)).toBeNull();
    expect(stepStop(0, 0, false)).toBeNull();
  });
});

describe('pickTabStop', () => {
  const live = (_: string) => true;

  it('is the last row that had focus while it is still there', () => {
    expect(pickTabStop(['a', 'b', 'c'], 'b', live)).toBe('b');
  });

  it('is the first row when none had focus, or the one that did is gone', () => {
    expect(pickTabStop(['a', 'b'], null, live)).toBe('a');
    expect(pickTabStop(['a', 'b'], 'z', (r) => r !== 'z')).toBe('a');
  });

  it('is nothing when there are no rows', () => {
    expect(pickTabStop([], 'a', live)).toBeNull();
  });
});

describe('reorderKey', () => {
  it('reads ⌥↑ as one place up and ⌥↓ as one place down', () => {
    expect(reorderKey(key({ key: 'ArrowUp', altKey: true }))).toBe(-1);
    expect(reorderKey(key({ key: 'ArrowDown', altKey: true }))).toBe(1);
  });

  it('leaves plain arrows and other chords to their own rules', () => {
    expect(reorderKey(key({ key: 'ArrowUp' }))).toBeNull();
    expect(reorderKey(key({ key: 'ArrowDown', altKey: true, shiftKey: true }))).toBeNull();
    expect(reorderKey(key({ key: 'ArrowDown', altKey: true, metaKey: true }))).toBeNull();
    expect(reorderKey(key({ key: 'ArrowLeft', altKey: true }))).toBeNull();
  });
});
