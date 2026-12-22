import { describe, expect, it } from 'vitest';
import { fittedWidth, keptLetters } from './fit-text';

/** Ten letters of 7px each. */
const widthTo = (n: number) => n * 7;

describe('fittedWidth', () => {
  it('leaves a text that fits alone', () => {
    expect(fittedWidth(widthTo, 10, 70, 10)).toBeNull();
  });

  it('ends the box right after the last whole letter and the ellipsis', () => {
    // 50px of room holds five letters (35) and the ellipsis (10), not six (52).
    expect(fittedWidth(widthTo, 10, 50, 10)).toBe(45);
  });

  it('keeps only the ellipsis where no letter fits', () => {
    expect(fittedWidth(widthTo, 10, 12, 10)).toBe(10);
  });
});

describe('keptLetters', () => {
  it('keeps the whole name where the lines hold it', () => {
    expect(keptLetters(10, (n) => n <= 10)).toBeNull();
  });

  it('keeps as many letters as fit, so the words after the name stay on screen', () => {
    expect(keptLetters(40, (n) => n <= 27)).toBe(27);
  });

  it('keeps none where not even one fits', () => {
    expect(keptLetters(10, () => false)).toBe(0);
  });
});
