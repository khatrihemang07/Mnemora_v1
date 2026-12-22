import { describe, expect, it } from 'vitest';
import { goToLabel, inlineCountTone } from './nav-look';

describe('goToLabel', () => {
  it('names where a sidebar row goes', () => {
    expect(goToLabel('Todo')).toBe('Go to Todo');
    expect(goToLabel('Journal')).toBe('Go to Journal');
  });
});

describe('inlineCountTone', () => {
  it('is a plain grey number by default', () => {
    expect(inlineCountTone({ count: 21, alert: false })).toBe('plain');
  });
  it('turns red while a Task is overdue', () => {
    expect(inlineCountTone({ count: 9, alert: true })).toBe('danger');
  });
  it('keeps the colour of Sync and of a warning', () => {
    expect(inlineCountTone({ count: 0, alert: false, tone: 'sync' })).toBe('sync');
    expect(inlineCountTone({ count: 0, alert: true, tone: 'warn' })).toBe('warn');
  });
});
