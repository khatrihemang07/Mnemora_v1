import { describe, expect, it } from 'vitest';
import { cardMaxHeight, swipeCloses } from './quick-add-card';

describe('cardMaxHeight', () => {
  it('keeps the whole card within 40% of the screen above the keyboard', () => {
    expect(cardMaxHeight(2000, 800)).toBe(368);
  });
  it('never goes under 72px, even with a huge keyboard', () => {
    expect(cardMaxHeight(600, 560)).toBe(72);
  });
  it('without a keyboard it is 40% of the whole screen', () => {
    expect(cardMaxHeight(1000, 0)).toBe(288);
  });
});

describe('swipeCloses (dy > 0 is the finger moving down, velocity in px per ms)', () => {
  it('a long slow pull down closes', () => {
    expect(swipeCloses({ dy: 70, velocity: 0.05 })).toBe(true);
  });
  it('a short slow pull does not', () => {
    expect(swipeCloses({ dy: 30, velocity: 0.05 })).toBe(false);
  });
  it('a short quick flick down closes', () => {
    expect(swipeCloses({ dy: 30, velocity: 0.8 })).toBe(true);
  });
  it('an upward move never closes', () => {
    expect(swipeCloses({ dy: -90, velocity: -1 })).toBe(false);
  });
});
