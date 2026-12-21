import { describe, expect, it } from 'vitest';
import {
  canSendComment,
  columnOverflows,
  composerKey,
  DOCK_EXTRA,
  leaveDecision,
  pinsComposer,
  RELEASE_MARGIN,
} from './comment-composer';

const key = (k: string, o: { shift?: boolean; composing?: boolean } = {}) =>
  composerKey({ key: k, shift: o.shift ?? false, composing: o.composing ?? false });

describe('pinsComposer', () => {
  it('pins only with comments and a column that scrolls', () => {
    expect(pinsComposer(0, true)).toBe(false);
    expect(pinsComposer(1, false)).toBe(false);
    expect(pinsComposer(1, true)).toBe(true);
    expect(pinsComposer(12, true)).toBe(true);
    expect(pinsComposer(12, false)).toBe(false);
  });
});

describe('columnOverflows', () => {
  it('inline: overflows when the content is taller than the column', () => {
    expect(columnOverflows(500, 500, false)).toBe(false);
    expect(columnOverflows(501, 500, false)).toBe(true);
  });
  it('docked: goes back inline when the content is short, however short the scroller reads', () => {
    // 4 comments deleted down to 1: the content is far below the column.
    expect(columnOverflows(200, 400, true, 80)).toBe(false);
    expect(columnOverflows(0, 400, true, 80)).toBe(false);
  });
  it('docked: stays docked while the content fills the column', () => {
    expect(columnOverflows(420, 400, true, 80)).toBe(true);
    expect(columnOverflows(900, 400, true, 80)).toBe(true);
  });
  it('docked: lets go only with the release margin to spare (no flip-flop)', () => {
    const limit = 400 + DOCK_EXTRA - RELEASE_MARGIN;
    expect(columnOverflows(limit, 400, true, 80)).toBe(false);
    expect(columnOverflows(limit + 1, 400, true, 80)).toBe(true);
    // Inline it would pin at content > client + DOCK_EXTRA: the docked limit is below that.
    expect(limit).toBeLessThan(400 + DOCK_EXTRA);
  });
});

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
