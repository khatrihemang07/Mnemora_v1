import { describe, expect, it } from 'vitest';
import { cssTimeMs } from './css-time';

describe('cssTimeMs', () => {
  it('reads seconds as the --dur token is written', () => {
    expect(cssTimeMs('.14s')).toBeCloseTo(140);
    expect(cssTimeMs(' 0.14s ')).toBeCloseTo(140);
    expect(cssTimeMs('1s')).toBe(1000);
  });
  it('reads milliseconds and bare numbers', () => {
    expect(cssTimeMs('140ms')).toBe(140);
    expect(cssTimeMs('140')).toBe(140);
  });
  it('is zero for Reduce motion and for junk', () => {
    expect(cssTimeMs('0s')).toBe(0);
    expect(cssTimeMs('0ms')).toBe(0);
    expect(cssTimeMs('')).toBe(0);
    expect(cssTimeMs('calc(1s)')).toBe(0);
  });
});
