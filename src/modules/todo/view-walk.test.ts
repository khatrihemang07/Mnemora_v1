import { describe, expect, it } from 'vitest';
import { macNeighbour, phoneNeighbour, phoneSwipe } from './view-walk';
import { listView, smartView } from './views';

describe('phoneNeighbour', () => {
  it('walks Inbox, Today, Upcoming; ☰ is the end', () => {
    expect(phoneNeighbour('inbox', 1)).toBe('today');
    expect(phoneNeighbour('today', 1)).toBe('upcoming');
    expect(phoneNeighbour('today', -1)).toBe('inbox');
    expect(phoneNeighbour('upcoming', -1)).toBe('today');
  });

  it('opens the Lists past Upcoming', () => {
    expect(phoneNeighbour('upcoming', 1)).toBe('lists');
  });

  it('has nothing before Inbox', () => {
    expect(phoneNeighbour('inbox', -1)).toBeNull();
  });

  it('goes from ☰ to Upcoming towards it and nowhere the other way', () => {
    expect(phoneNeighbour('more', -1)).toBe('upcoming');
    expect(phoneNeighbour('more', 1)).toBeNull();
  });
});

describe('macNeighbour', () => {
  it('walks Inbox, Today, Upcoming, All, Done and stops at the ends', () => {
    expect(macNeighbour(smartView('inbox'), 1)).toEqual(smartView('today'));
    expect(macNeighbour(smartView('upcoming'), 1)).toEqual(smartView('all'));
    expect(macNeighbour(smartView('all'), 1)).toEqual(smartView('done'));
    expect(macNeighbour(smartView('done'), -1)).toEqual(smartView('all'));
    expect(macNeighbour(smartView('inbox'), -1)).toBeNull();
    expect(macNeighbour(smartView('done'), 1)).toBeNull();
  });

  it('goes from a List to Done towards the right end, nowhere the other way', () => {
    expect(macNeighbour(listView('a'), 1)).toEqual(smartView('done'));
    expect(macNeighbour(listView('a'), -1)).toBeNull();
  });
});

describe('phoneSwipe', () => {
  it('slides to the next view when the finger goes left, the previous when it goes right', () => {
    expect(phoneSwipe(smartView('inbox'), 1)).toEqual({ kind: 'view', view: smartView('today') });
    expect(phoneSwipe(smartView('upcoming'), -1)).toEqual({
      kind: 'view',
      view: smartView('today'),
    });
  });

  it('opens the Lists sheet past Upcoming, with no page to slide in', () => {
    expect(phoneSwipe(smartView('upcoming'), 1)).toEqual({ kind: 'lists' });
  });

  it('hands both ends to the Module pager', () => {
    expect(phoneSwipe(smartView('inbox'), -1)).toBeNull();
    expect(phoneSwipe(smartView('done'), 1)).toBeNull();
    expect(phoneSwipe(listView('a'), 1)).toBeNull();
  });

  it('walks back to Upcoming from All, Done and a List', () => {
    for (const view of [smartView('all'), smartView('done'), listView('a')]) {
      expect(phoneSwipe(view, -1)).toEqual({ kind: 'view', view: smartView('upcoming') });
    }
  });
});
