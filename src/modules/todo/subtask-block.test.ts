import { describe, expect, it } from 'vitest';
import {
  HIDDEN_LIMIT,
  hideCompletedLabel,
  parseHiddenIds,
  progressRing,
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
