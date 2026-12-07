import { describe, expect, it } from 'vitest';
import { rovingIndex } from './roving';

describe('rovingIndex', () => {
  it('moves down and up one row, wrapping at the ends', () => {
    expect(rovingIndex(4, 1, 'ArrowDown')).toBe(2);
    expect(rovingIndex(4, 1, 'ArrowUp')).toBe(0);
    expect(rovingIndex(4, 3, 'ArrowDown')).toBe(0);
    expect(rovingIndex(4, 0, 'ArrowUp')).toBe(3);
  });

  it('jumps to the first and last row with Home and End', () => {
    expect(rovingIndex(4, 2, 'Home')).toBe(0);
    expect(rovingIndex(4, 1, 'End')).toBe(3);
  });

  it('starts at the first row going down and the last going up when nothing has focus', () => {
    expect(rovingIndex(3, -1, 'ArrowDown')).toBe(0);
    expect(rovingIndex(3, -1, 'ArrowUp')).toBe(2);
  });

  it('ignores other keys and an empty list', () => {
    expect(rovingIndex(4, 1, 'a')).toBeNull();
    expect(rovingIndex(0, -1, 'ArrowDown')).toBeNull();
  });
});
