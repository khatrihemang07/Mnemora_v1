import { describe, expect, it } from 'vitest';
import {
  CARD_REST,
  cardDropDelayMs,
  cardMaxHeight,
  cardPosition,
  swipeCloses,
} from './quick-add-card';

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

describe('cardDropDelayMs (when the card goes to the bottom of the screen)', () => {
  const away = { keyboardOpen: false, pickerUp: false, pickerSinceKeyboard: false };

  it('drops at once when the keyboard is hidden by the person', () => {
    expect(cardDropDelayMs(away)).toBe(100);
  });
  it('stays while the keyboard is up', () => {
    expect(cardDropDelayMs({ ...away, keyboardOpen: true })).toBeNull();
  });
  it('holds its place while a menu, picker or question is up', () => {
    expect(cardDropDelayMs({ ...away, pickerUp: true, pickerSinceKeyboard: true })).toBeNull();
  });
  it('gives the keyboard time to come back after a picker', () => {
    expect(cardDropDelayMs({ ...away, pickerSinceKeyboard: true })).toBe(600);
  });
});

describe('cardPosition (where the bottom of the card goes, and whether it may slide there)', () => {
  const up = { keyboardOpen: true, inset: 300, heldHeight: 0 };
  const down = { keyboardOpen: false, inset: 0, heldHeight: 0 };

  it('rides on the keyboard without sliding while it rises', () => {
    expect(cardPosition(up)).toEqual({ bottom: '300px', slides: false });
  });
  it('follows the pan of the WebView at once, down to the very bottom of the layout', () => {
    expect(cardPosition({ ...up, inset: 13, heldHeight: 300 })).toEqual({
      bottom: '13px',
      slides: false,
    });
    expect(cardPosition({ ...up, inset: 0, heldHeight: 300 })).toEqual({
      bottom: '0px',
      slides: false,
    });
  });
  it('holds the height of the whole keyboard when it is taken away, never under the navigation bar', () => {
    expect(cardPosition({ ...down, heldHeight: 300 })).toEqual({
      bottom: `max(300px, ${CARD_REST})`,
      slides: false,
    });
  });
  it('slides only on its way to the bottom', () => {
    expect(cardPosition(down)).toEqual({ bottom: CARD_REST, slides: true });
  });
});
