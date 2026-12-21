import { describe, expect, it } from 'vitest';
import { addRowLabel, childrenAction, metaOrder } from './row-meta';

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

describe('childrenAction', () => {
  const parent = { parent_title: null, child_total: 3 };
  const sub = { parent_title: 'Trip', child_total: 2 };

  it('keeps the phone and every non-date view folding the stored way', () => {
    expect(childrenAction(parent, { dateView: true, phone: true, inline: false })).toBe('fold');
    expect(childrenAction(parent, { dateView: false, phone: false, inline: false })).toBe('fold');
  });
  it('lets a parent in a date view toggle its Sub-tasks inline', () => {
    expect(childrenAction(parent, { dateView: true, phone: false, inline: false })).toBe('inline');
  });
  it('opens a Sub-task that has children, on its own day or under its parent', () => {
    expect(childrenAction(sub, { dateView: true, phone: false, inline: false })).toBe('open');
    expect(childrenAction(parent, { dateView: true, phone: false, inline: true })).toBe('open');
  });
  it('shows nothing without children', () => {
    expect(
      childrenAction(
        { parent_title: null, child_total: 0 },
        { dateView: true, phone: false, inline: false },
      ),
    ).toBeNull();
  });
});
