import { describe, expect, it } from 'vitest';
import { armOrder, byWalkOrder, withinReach } from './pager-slots';

describe('byWalkOrder', () => {
  it('puts the pages in walk order, whichever is current', () => {
    const slots = [
      { id: 'todo', side: 0 },
      { id: 'journal', side: -1 },
      { id: 'activity', side: 1 },
    ];
    expect(byWalkOrder(slots).map((s) => s.id)).toEqual(['journal', 'todo', 'activity']);
  });

  it('keeps the same order when the current page changes, so no mounted page is moved in the DOM', () => {
    // Moving a page's element resets its scroll position: the order must not depend on who is current.
    const before = byWalkOrder([
      { id: 'journal', side: 0 },
      { id: 'todo', side: 1 },
    ]).map((s) => s.id);
    const after = byWalkOrder([
      { id: 'todo', side: 0 },
      { id: 'journal', side: -1 },
    ]).map((s) => s.id);
    expect(after).toEqual(before);
  });

  it('does not change its input', () => {
    const slots = [
      { id: 'b', side: 1 },
      { id: 'a', side: 0 },
    ];
    byWalkOrder(slots);
    expect(slots[0]?.id).toBe('b');
  });
});

describe('armOrder', () => {
  const prev = { id: 'journal' };
  const next = { id: 'activity' };

  it('arms the neighbour in the direction of the last swipe first', () => {
    expect(armOrder(prev, next, 1).map((e) => e.id)).toEqual(['activity', 'journal']);
    expect(armOrder(prev, next, -1).map((e) => e.id)).toEqual(['journal', 'activity']);
  });

  it('leaves out an end of the walk', () => {
    expect(armOrder(undefined, next, -1).map((e) => e.id)).toEqual(['activity']);
  });

  it('prefers the next page when nothing was swiped yet', () => {
    expect(armOrder(prev, next, 0).map((e) => e.id)).toEqual(['activity', 'journal']);
  });
});

describe('withinReach', () => {
  const walk = ['home', 'journal', 'todo', 'activity', 'settings'];

  it('keeps the current page and its two neighbours only', () => {
    expect(withinReach(walk, 'todo', ['home', 'journal', 'todo', 'activity', 'settings'])).toEqual([
      'journal',
      'todo',
      'activity',
    ]);
  });

  it('drops everything when the current page is not in the walk', () => {
    expect(withinReach(walk, 'nowhere', ['journal'])).toEqual([]);
  });
});
