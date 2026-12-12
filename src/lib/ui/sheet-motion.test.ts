import { describe, expect, it } from 'vitest';
import { openingHeight, scrimOpacity } from './sheet-motion';

const H = 800;

describe('openingHeight', () => {
  it('fit is the content height, capped at 0.62 of the viewport', () => {
    expect(openingHeight('fit', H, 300)).toBe(300);
    expect(openingHeight('fit', H, 2000)).toBeCloseTo(496);
  });
  it('a number is a fraction of the viewport, capped by the content', () => {
    expect(openingHeight(0.5, H, 2000)).toBe(400);
    expect(openingHeight(0.5, H, 250)).toBe(250);
  });
  it('a callback decides, then content and the minimum clamp it', () => {
    expect(openingHeight((vh, ch) => vh - ch, H, 600)).toBe(200);
    expect(openingHeight(() => 5000, H, 600)).toBe(600);
    expect(openingHeight(() => 10, H, 600)).toBe(120);
  });
  it('a sheet shorter than the minimum opens at its content', () => {
    expect(openingHeight('fit', H, 80)).toBe(80);
    expect(openingHeight(() => 10, H, 80)).toBe(80);
  });
});

describe('scrimOpacity', () => {
  it('follows progress to the opening height', () => {
    expect(scrimOpacity(0, 400)).toBe(0);
    expect(scrimOpacity(200, 400)).toBe(0.5);
    expect(scrimOpacity(900, 400)).toBe(1);
    expect(scrimOpacity(10, 0)).toBe(1);
  });
});
