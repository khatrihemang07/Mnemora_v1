import { describe, expect, it } from 'vitest';
import { enterAction } from './enter-keys';

describe('enterAction', () => {
  it('lets the slash menu take Enter and Shift+Enter first', () => {
    expect(enterAction(false, true, true)).toBe('pick');
    expect(enterAction(true, true, true)).toBe('pick');
    expect(enterAction(false, true, false)).toBe('pick');
  });
  it('finishes on Enter when the editor has a finish action', () => {
    expect(enterAction(false, false, true)).toBe('finish');
  });
  it('makes Shift+Enter a new line even then', () => {
    expect(enterAction(true, false, true)).toBe('newline');
  });
  it('keeps Enter a new line with no finish action (Sync merge box) or on a phone', () => {
    expect(enterAction(false, false, false)).toBe('newline');
    expect(enterAction(true, false, false)).toBe('newline');
  });
});
