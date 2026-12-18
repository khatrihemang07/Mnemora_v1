import { describe, expect, it } from 'vitest';
import { contextOpensMenu, startsGesture } from './next-gesture';

/** An element that matches the selectors given. */
const el = (...matches: string[]) =>
  ({ closest: (sel: string) => (matches.some((m) => sel.includes(m)) ? {} : null) }) as never;

describe('startsGesture', () => {
  it('starts on the line', () => {
    expect(startsGesture(el(), 'swipe')).toBe(true);
    expect(startsGesture(el(), 'press')).toBe(true);
  });
  it('never starts inside the Reply box or a field', () => {
    expect(startsGesture(el('[data-compose]'), 'swipe')).toBe(false);
    expect(startsGesture(el('[data-compose]'), 'press')).toBe(false);
    expect(startsGesture(el('textarea'), 'swipe')).toBe(false);
  });
  it('lets a swipe begin on an action button but not a press', () => {
    expect(startsGesture(el('[data-actions]'), 'swipe')).toBe(true);
    expect(startsGesture(el('[data-actions]'), 'press')).toBe(false);
  });
  it('does not press over selected text', () => {
    expect(startsGesture(el(), 'press', 'some words')).toBe(false);
    expect(startsGesture(el(), 'swipe', 'some words')).toBe(true);
  });
});

describe('contextOpensMenu', () => {
  it('keeps a phone long-press on an action button inert', () => {
    expect(contextOpensMenu(el('[data-actions]'), true)).toBe(false);
  });
  it('opens from the line on a phone, and from anywhere on a desktop', () => {
    expect(contextOpensMenu(el(), true)).toBe(true);
    expect(contextOpensMenu(el('[data-actions]'), false)).toBe(true);
  });
});
