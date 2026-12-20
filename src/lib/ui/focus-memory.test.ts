import { describe, expect, it } from 'vitest';
import { firstLive } from './focus-memory';

describe('firstLive', () => {
  const live = (n: number) => n > 0;
  it('takes the first live candidate in order', () => {
    expect(firstLive([0, 2, 3], live)).toBe(2);
  });
  it('skips nothing-values', () => {
    expect(firstLive([null, undefined, 4], live)).toBe(4);
  });
  it('is null when none is live', () => {
    expect(firstLive([0, null], live)).toBeNull();
  });
});
