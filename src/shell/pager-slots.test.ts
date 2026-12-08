import { describe, expect, it } from 'vitest';
import { armOrder, byWalkOrder, refillAfterPromote, settleMount, withinReach } from './pager-slots';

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

describe('settleMount', () => {
  const walk = ['home', 'journal', 'todo', 'activity', 'settings', 'more'];

  it('mounts the page that becomes two away in the direction of travel', () => {
    // Committing from todo to activity on: the window around activity is journal..more.
    const mounted = ['journal', 'todo', 'activity', 'settings'];
    expect(settleMount(walk, 'todo', 1, mounted)).toBe('more');
    expect(
      settleMount(walk, 'activity', -1, ['todo', 'activity', 'settings', 'journal', 'more']),
    ).toBe('home');
  });

  it('mounts a missing page one away from the new current page first', () => {
    // todo -> activity with settings not mounted yet: it will be next to the screen.
    expect(settleMount(walk, 'todo', 1, ['journal', 'todo', 'activity'])).toBe('settings');
  });

  it('is nothing when the window already holds what the direction needs', () => {
    expect(
      settleMount(walk, 'todo', 1, ['journal', 'todo', 'activity', 'settings', 'more']),
    ).toBeUndefined();
  });

  it('is nothing at the end of the walk, or when there is no page to go to', () => {
    expect(settleMount(walk, 'settings', 1, ['activity', 'settings', 'more'])).toBeUndefined();
    expect(settleMount(walk, 'more', 1, ['more'])).toBeUndefined();
    expect(settleMount(walk, 'nowhere', 1, [])).toBeUndefined();
  });
});

describe('refillAfterPromote', () => {
  const base = { refill: 'more', armed: ['todo'], hadSettle: false, caught: false };

  it('mounts when no settle ran (Reduce motion, skipped slide)', () => {
    expect(refillAfterPromote(base)).toBe(true);
  });

  it('leaves it to idle arming when a settle ran', () => {
    expect(refillAfterPromote({ ...base, hadSettle: true })).toBe(false);
  });

  it('leaves it to idle arming when a touch caught the settle', () => {
    expect(refillAfterPromote({ ...base, hadSettle: true, caught: true })).toBe(false);
    expect(refillAfterPromote({ ...base, caught: true })).toBe(false);
  });

  it('does nothing without a refill or when it is already armed', () => {
    expect(refillAfterPromote({ ...base, refill: undefined })).toBe(false);
    expect(refillAfterPromote({ ...base, armed: ['more'] })).toBe(false);
  });
});
