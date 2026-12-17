import { describe, expect, it } from 'vitest';
import { macNeighbour, phoneNeighbour, phoneSettle, tabKeyTarget } from './view-walk';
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

describe('phoneSettle', () => {
  const centers = [50, 150, 250, 330];
  const base = { centers, stepPx: 100 };

  it('settles on the nearest segment', () => {
    expect(phoneSettle({ ...base, from: 'inbox', dx: 160, velocity: 0 })).toBe('upcoming');
    expect(phoneSettle({ ...base, from: 'upcoming', dx: -110, velocity: 0 })).toBe('today');
  });

  it('stays when the pill stays nearest to where it began', () => {
    expect(phoneSettle({ ...base, from: 'today', dx: 20, velocity: 0 })).toBeNull();
  });

  it('moves one on a flick', () => {
    expect(phoneSettle({ ...base, from: 'today', dx: 40, velocity: 0.6 })).toBe('upcoming');
    expect(phoneSettle({ ...base, from: 'today', dx: -40, velocity: -0.6 })).toBe('inbox');
  });

  it('opens the Lists past Upcoming, by drag or flick', () => {
    expect(phoneSettle({ ...base, from: 'upcoming', dx: 80, velocity: 0 })).toBe('lists');
    expect(phoneSettle({ ...base, from: 'upcoming', dx: 40, velocity: 0.6 })).toBe('lists');
  });

  it('does nothing past Inbox, or towards the right from ☰', () => {
    expect(phoneSettle({ ...base, from: 'inbox', dx: -40, velocity: -0.6 })).toBeNull();
    expect(phoneSettle({ ...base, from: 'more', dx: 40, velocity: 0.6 })).toBeNull();
  });

  it('goes from ☰ to Upcoming on a swipe towards it', () => {
    expect(phoneSettle({ ...base, from: 'more', dx: -40, velocity: -0.6 })).toBe('upcoming');
    expect(phoneSettle({ ...base, from: 'more', dx: -90, velocity: 0 })).toBe('upcoming');
  });
});

describe('tabKeyTarget', () => {
  it('moves focus along the tabs, stopping at the ends', () => {
    expect(tabKeyTarget(1, 'ArrowRight', 4)).toBe(2);
    expect(tabKeyTarget(1, 'ArrowLeft', 4)).toBe(0);
    expect(tabKeyTarget(0, 'ArrowLeft', 4)).toBe(0);
    expect(tabKeyTarget(3, 'ArrowRight', 4)).toBe(3);
  });

  it('jumps to the ends on Home and End, and ignores other keys', () => {
    expect(tabKeyTarget(2, 'Home', 4)).toBe(0);
    expect(tabKeyTarget(1, 'End', 4)).toBe(3);
    expect(tabKeyTarget(1, 'a', 4)).toBeNull();
  });
});
