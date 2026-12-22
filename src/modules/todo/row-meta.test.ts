import { describe, expect, it } from 'vitest';
import {
  addRowLabel,
  childrenAction,
  foldInGutter,
  hoverActions,
  listAtRight,
  metaOrder,
  subtaskChip,
} from './row-meta';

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
    expect(order.slice(0, 3)).toEqual(['date', 'repeat', 'closed']);
    const at = (k: string) => order.indexOf(k as never);
    expect(at('date')).toBeLessThan(at('children'));
    expect(at('children')).toBeLessThan(at('comments'));
    for (const extra of ['time', 'steps']) expect(at('comments')).toBeLessThan(at(extra));
  });

  it('puts Repeat right after the date on desktop', () => {
    const order = metaOrder(false);
    expect(order[order.indexOf('date') + 1]).toBe('repeat');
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
  it('only counts in the desktop Task modal: a plain figure, with nothing to press', () => {
    const modal = { dateView: true, phone: false, inline: true, modal: true };
    expect(childrenAction(sub, modal)).toBe('count');
    expect(childrenAction({ parent_title: 'Trip', child_total: 0 }, modal)).toBeNull();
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

describe('foldInGutter', () => {
  it('puts the stored fold in the left gutter on desktop only', () => {
    expect(foldInGutter('fold', false)).toBe(true);
    expect(foldInGutter('fold', true)).toBe(false);
  });

  it('leaves the inline and open counts in the meta line', () => {
    expect(foldInGutter('inline', false)).toBe(false);
    expect(foldInGutter('open', false)).toBe(false);
    expect(foldInGutter(null, false)).toBe(false);
  });
});

describe('listAtRight', () => {
  const home = { name: 'Home' };

  it('shows the Task’s own List on desktop', () => {
    expect(listAtRight(home, false, false)).toBe(home);
    expect(listAtRight(home, true, false)).toBe(home);
  });

  it('shows Inbox for a List-less Task where the view lists Lists', () => {
    expect(listAtRight(null, true, false)).toBe('inbox');
    expect(listAtRight(null, false, false)).toBeNull();
  });

  it('is never used on the phone', () => {
    expect(listAtRight(home, true, true)).toBeNull();
    expect(listAtRight(null, true, true)).toBeNull();
  });
});

describe('hoverActions', () => {
  it('offers the five icons on an open row', () => {
    expect(hoverActions('open')).toEqual(['day', 'edit', 'when', 'comment', 'more']);
  });

  it('offers Comment and ⋯ on a done or Won’t do row', () => {
    expect(hoverActions('done')).toEqual(['comment', 'more']);
    expect(hoverActions('wont')).toEqual(['comment', 'more']);
  });
});

describe('subtaskChip', () => {
  const counts = { child_done: 0, child_total: 5 };

  it('points right while closed and says what a press shows', () => {
    expect(subtaskChip('inline', false, counts)).toEqual({
      text: '0/5',
      open: false,
      tip: 'Show sub-tasks, 0 of 5 completed',
    });
  });

  it('points down while open', () => {
    expect(subtaskChip('inline', true, counts)).toEqual({
      text: '0/5',
      open: true,
      tip: 'Hide sub-tasks, 0 of 5 completed',
    });
  });

  it('stays pointing right where it opens the Sub-task instead', () => {
    expect(subtaskChip('open', true, counts)).toEqual({
      text: '0/5',
      open: false,
      tip: 'Open sub-tasks, 0 of 5 completed',
    });
  });
});
