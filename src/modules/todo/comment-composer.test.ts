import { describe, expect, it } from 'vitest';
import { canSendComment, commentSave, composerKey, leaveDecision } from './comment-composer';

const key = (k: string, o: { shift?: boolean; composing?: boolean } = {}) =>
  composerKey({ key: k, shift: o.shift ?? false, composing: o.composing ?? false });

describe('canSendComment', () => {
  it('needs text or files', () => {
    expect(canSendComment('', false)).toBe(false);
    expect(canSendComment('  \n ', false)).toBe(false);
    expect(canSendComment('hi', false)).toBe(true);
    expect(canSendComment('', true)).toBe(true);
  });
});

describe('composerKey', () => {
  it('posts on Enter, breaks the line on Shift+Enter, collapses on Esc', () => {
    expect(key('Enter')).toBe('send');
    expect(key('Enter', { shift: true })).toBe(null);
    expect(key('Escape')).toBe('collapse');
    expect(key('a')).toBe(null);
  });

  it('leaves Enter alone while an input method is composing', () => {
    expect(key('Enter', { composing: true })).toBe(null);
  });
});

describe('leaveDecision', () => {
  it('collapses at once when nothing is typed, asks otherwise', () => {
    expect(leaveDecision('', false)).toBe('collapse');
    expect(leaveDecision('   ', false)).toBe('collapse');
    expect(leaveDecision('half a thought', false)).toBe('ask');
    expect(leaveDecision('', true)).toBe('ask');
  });
});

describe('commentSave: an edit against the text it opened on', () => {
  it('writes nothing when the text was not touched and a newer one arrived', () => {
    expect(commentSave('Old', 'Old', 'Theirs', false)).toBeNull();
  });

  it('writes the user’s text when both sides changed', () => {
    expect(commentSave('Mine ', 'Old', 'Theirs', false)).toBe('Mine');
  });

  it('sends the newest text with a change of files only', () => {
    expect(commentSave('Old', 'Old', 'Theirs', true)).toBe('Theirs');
  });

  it('writes nothing when the text ends as it is stored', () => {
    expect(commentSave('Same', 'Old', 'Same', false)).toBeNull();
    expect(commentSave('Old ', 'Old', 'Old', false)).toBeNull();
  });
});
