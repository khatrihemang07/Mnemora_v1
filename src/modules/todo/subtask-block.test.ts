import { describe, expect, it } from 'vitest';
import {
  drawnSubtasks,
  focusAfterClose,
  focusAfterRedraw,
  HIDDEN_LIMIT,
  hideCompletedLabel,
  parseHiddenIds,
  progressRing,
  subtaskHeader,
  toggleHidden,
  visibleSubtasks,
} from './subtask-block';

describe('progressRing', () => {
  it('is empty with no Sub-tasks or none done', () => {
    expect(progressRing(0, 0, 10).filled).toBe(0);
    expect(progressRing(0, 4, 10).filled).toBe(0);
  });

  it('fills the share that is done', () => {
    const ring = progressRing(1, 4, 10);
    expect(ring.circumference).toBeCloseTo(2 * Math.PI * 10);
    expect(ring.fraction).toBe(0.25);
    expect(ring.filled).toBeCloseTo(ring.circumference / 4);
  });

  it('is full when all are done, and never past full', () => {
    expect(progressRing(4, 4, 10).fraction).toBe(1);
    expect(progressRing(5, 4, 10).fraction).toBe(1);
  });
});

describe('visibleSubtasks', () => {
  const rows = [
    { id: 'a', state: 'open' },
    { id: 'b', state: 'done' },
    { id: 'c', state: 'wont' },
    { id: 'd', state: 'open' },
  ];

  it('keeps every row while completed ones are shown', () => {
    expect(visibleSubtasks(rows, false).map((r) => r.id)).toEqual(['a', 'b', 'c', 'd']);
  });

  it('drops done and Won’t do rows while they are hidden', () => {
    expect(visibleSubtasks(rows, true).map((r) => r.id)).toEqual(['a', 'd']);
  });

  it('keeps one named row even when it is completed', () => {
    expect(visibleSubtasks(rows, true, 'b').map((r) => r.id)).toEqual(['a', 'b', 'd']);
  });
});

describe('hideCompletedLabel', () => {
  it('names what the button will do', () => {
    expect(hideCompletedLabel(false)).toBe('Hide completed');
    expect(hideCompletedLabel(true)).toBe('Show completed');
  });
});

describe('remembering Hide completed per Task', () => {
  it('reads a stored list and ignores anything else', () => {
    expect(parseHiddenIds('["a","b"]')).toEqual(['a', 'b']);
    expect(parseHiddenIds(null)).toEqual([]);
    expect(parseHiddenIds('nope')).toEqual([]);
    expect(parseHiddenIds('{"a":1}')).toEqual([]);
    expect(parseHiddenIds('["a",3]')).toEqual(['a']);
  });

  it('adds and removes one Task', () => {
    expect(toggleHidden(['a'], 'b', true)).toEqual(['a', 'b']);
    expect(toggleHidden(['a', 'b'], 'a', false)).toEqual(['b']);
    expect(toggleHidden(['a'], 'a', true)).toEqual(['a']);
  });

  it('forgets the oldest past the limit', () => {
    const many = Array.from({ length: HIDDEN_LIMIT }, (_, i) => `t${i}`);
    const next = toggleHidden(many, 'new', true);
    expect(next).toHaveLength(HIDDEN_LIMIT);
    expect(next[0]).toBe('t1');
    expect(next.at(-1)).toBe('new');
  });
});

describe('drawnSubtasks', () => {
  const rows = [
    { id: 'a', state: 'done' },
    { id: 'b', state: 'open' },
    { id: 'c', state: 'wont' },
    { id: 'd', state: 'open' },
  ];
  const ids = (part: { id: string }[]) => part.map((r) => r.id);

  it('draws the open ones above the add row and the closed ones below it, each in their order', () => {
    const drawn = drawnSubtasks(rows, false);
    expect(ids(drawn.open)).toEqual(['b', 'd']);
    expect(ids(drawn.closed)).toEqual(['a', 'c']);
  });

  it('leaves completed ones out while they are hidden, but keeps the one open in the modal', () => {
    expect(ids(drawnSubtasks(rows, true).closed)).toEqual([]);
    expect(ids(drawnSubtasks(rows, true, 'c').closed)).toEqual(['c']);
  });
});

describe('subtaskHeader', () => {
  it('counts, with no progress until one is done', () => {
    expect(subtaskHeader(0, 3)).toEqual({ count: '0/3', progress: false });
  });

  it('shows the ring and Hide completed from the first one done', () => {
    expect(subtaskHeader(1, 3)).toEqual({ count: '1/3', progress: true });
  });
});

describe('focusAfterClose', () => {
  it('is the Sub-task added last', () => {
    expect(focusAfterClose('c', ['a', 'b', 'c'])).toBe('c');
  });

  it('is none (the add button) when nothing was added, or its row is not drawn', () => {
    expect(focusAfterClose(null, ['a'])).toBeNull();
    expect(focusAfterClose('z', ['a'])).toBeNull();
  });
});

describe('focusAfterRedraw', () => {
  const before = ['a', 'b', 'c'];

  it('follows the row to its new place', () => {
    expect(focusAfterRedraw('b', before, ['a', 'c', 'b'])).toBe('b');
  });

  it('takes the next row, else the one before, when the row is no longer drawn', () => {
    expect(focusAfterRedraw('b', before, ['a', 'c'])).toBe('c');
    expect(focusAfterRedraw('c', before, ['a', 'b'])).toBe('b');
  });

  it('has nowhere to go when no row is left', () => {
    expect(focusAfterRedraw('a', ['a'], [])).toBeNull();
  });
});
