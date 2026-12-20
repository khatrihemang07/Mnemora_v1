import { describe, expect, it } from 'vitest';
import { contextOpensMenu, startsPress } from './next-gesture';

/** An element that matches the selectors given. */
const el = (...matches: string[]) =>
  ({ closest: (sel: string) => (matches.some((m) => sel.includes(m)) ? {} : null) }) as never;

describe('startsPress', () => {
  it('starts on the line', () => {
    expect(startsPress(el())).toBe(true);
  });
  it('never starts inside the Reply box or a field', () => {
    expect(startsPress(el('[data-compose]'))).toBe(false);
    expect(startsPress(el('textarea'))).toBe(false);
  });
  it('leaves an action button to its own tap', () => {
    expect(startsPress(el('[data-actions]'))).toBe(false);
  });
  it('does not press over selected text', () => {
    expect(startsPress(el(), 'some words')).toBe(false);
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
