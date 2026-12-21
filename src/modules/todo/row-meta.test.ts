import { describe, expect, it } from 'vitest';
import { addRowLabel, metaOrder } from './row-meta';

describe('metaOrder', () => {
  it('keeps the phone order: date, time, Repeat, closed, sub-tasks, checklist, comments', () => {
    expect(metaOrder(true)).toEqual([
      'date',
      'time',
      'repeat',
      'closed',
      'occurrence',
      'children',
      'steps',
      'comments',
    ]);
  });

  it('puts date, sub-tasks and comments first on desktop, then our extras', () => {
    const order = metaOrder(false);
    expect(order.slice(0, 2)).toEqual(['date', 'closed']);
    const at = (k: string) => order.indexOf(k as never);
    expect(at('date')).toBeLessThan(at('children'));
    expect(at('children')).toBeLessThan(at('comments'));
    for (const extra of ['time', 'repeat', 'steps']) expect(at('comments')).toBeLessThan(at(extra));
  });

  it('names every part once on both', () => {
    expect(new Set(metaOrder(false))).toEqual(new Set(metaOrder(true)));
    expect(metaOrder(false)).toHaveLength(8);
  });
});

describe('addRowLabel', () => {
  it('renames "New task" to "Add task" on desktop only', () => {
    expect(addRowLabel('New task', false)).toBe('Add task');
    expect(addRowLabel('New task', true)).toBe('New task');
  });

  it('leaves other words alone', () => {
    expect(addRowLabel('Add to this day', false)).toBe('Add to this day');
  });
});
