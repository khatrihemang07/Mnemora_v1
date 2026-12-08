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
  const walk = ['home', 'journal', 'todo', 'activity', 'settings', 'more', 'last'];

  it('arms nearest first, the direction of the last swipe first within a distance', () => {
    expect(armOrder(walk, 'activity', 1)).toEqual(['settings', 'todo', 'more', 'journal']);
    expect(armOrder(walk, 'activity', -1)).toEqual(['todo', 'settings', 'journal', 'more']);
  });

  it('prefers the next page when nothing was swiped yet', () => {
    expect(armOrder(walk, 'activity', 0)).toEqual(['settings', 'todo', 'more', 'journal']);
  });

  it('leaves out what lies beyond an end of the walk', () => {
    expect(armOrder(walk, 'home', -1)).toEqual(['journal', 'todo']);
    expect(armOrder(walk, 'last', 1)).toEqual(['more', 'settings']);
  });

  it('is empty when the current page is not in the walk', () => {
    expect(armOrder(walk, 'nowhere', 1)).toEqual([]);
  });
});

describe('withinReach', () => {
  const walk = ['home', 'journal', 'todo', 'activity', 'settings', 'more'];

  it('keeps the current page and the two on each side', () => {
    expect(withinReach(walk, 'todo', walk)).toEqual([
      'home',
      'journal',
      'todo',
      'activity',
      'settings',
    ]);
  });

  it('drops pages beyond distance 2', () => {
    expect(withinReach(walk, 'home', walk)).toEqual(['home', 'journal', 'todo']);
  });

  it('drops everything when the current page is not in the walk', () => {
    expect(withinReach(walk, 'nowhere', ['journal'])).toEqual([]);
  });
});
