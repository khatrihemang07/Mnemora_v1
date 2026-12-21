import { describe, expect, it } from 'vitest';
import { crc32, gradientPng, png } from './mock-png';

describe('mock PNG', () => {
  it('computes the standard CRC-32', () => {
    expect(crc32(new TextEncoder().encode('123456789'))).toBe(0xcbf43926);
  });

  it('writes a PNG: signature, IHDR size and chunks that end in IEND', () => {
    const bytes = png(3, 2, () => [1, 2, 3]);
    expect([...bytes.slice(0, 8)]).toEqual([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]);
    const dv = new DataView(bytes.buffer);
    expect(dv.getUint32(16)).toBe(3);
    expect(dv.getUint32(20)).toBe(2);
    expect(new TextDecoder().decode(bytes.slice(-8, -4))).toBe('IEND');
  });

  it('makes a data URL of a small image', () => {
    const url = gradientPng([200, 120, 60], [60, 90, 200], 16);
    expect(url.startsWith('data:image/png;base64,')).toBe(true);
    expect(url.length).toBeLessThan(80_000);
  });
});
