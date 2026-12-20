import { describe, expect, it } from 'vitest';
import { rowIndexAt } from './row-at';

const rows = [
  { index: 5, start: 100, size: 50 },
  { index: 6, start: 150, size: 30 },
  { index: 7, start: 180, size: 20 },
];

describe('rowIndexAt', () => {
  it('finds the row holding the offset', () => {
    expect(rowIndexAt(rows, 160)).toBe(6);
    expect(rowIndexAt(rows, 100)).toBe(5);
  });
  it('is the last rendered row for an offset in the room after it', () => {
    expect(rowIndexAt(rows, 260)).toBe(7);
  });
  it('is the first rendered row above it', () => {
    expect(rowIndexAt(rows, 10)).toBe(5);
  });
  it('is 0 with nothing rendered', () => {
    expect(rowIndexAt([], 10)).toBe(0);
  });
});
