import { describe, expect, it } from 'vitest';
import {
  BAR,
  CARD_REST,
  cardDropDelayMs,
  cardMaxHeight,
  cardPosition,
  createAddedBar,
  dateChip,
  swipeCloses,
} from './quick-add-card';

describe('cardMaxHeight', () => {
  it('keeps the whole card within 40% of the screen above the keyboard', () => {
    expect(cardMaxHeight(2000, 800)).toBe(378);
  });
  it('never goes under 72px, even with a huge keyboard', () => {
    expect(cardMaxHeight(600, 560)).toBe(72);
  });
  it('without a keyboard it is 40% of the whole screen', () => {
    expect(cardMaxHeight(1000, 0)).toBe(298);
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

describe('the Added bar state', () => {
  it('the first add shows the bar and lifts the card', () => {
    const bar = createAddedBar();
    expect(bar.added()).toBe('show');
    expect(bar.up).toBe(true);
  });
  it('a second add while the bar is up only updates its text', () => {
    const bar = createAddedBar();
    bar.added();
    expect(bar.added()).toBe('update');
  });
  it('the first keystroke leaves; further ones and typing with no bar do nothing', () => {
    const bar = createAddedBar();
    expect(bar.typed()).toBe('none');
    bar.added();
    expect(bar.typed()).toBe('leave');
    expect(bar.typed()).toBe('none');
  });
  it('an add while it leaves lifts the card again; after the drop the next add shows it anew', () => {
    const bar = createAddedBar();
    bar.added();
    bar.typed();
    expect(bar.added()).toBe('show');
    bar.typed();
    bar.dropped();
    expect(bar.added()).toBe('show');
  });
  it('an add that arrives after the card began closing shows nothing', () => {
    const bar = createAddedBar();
    bar.shut();
    expect(bar.added()).toBe('none');
    expect(bar.up).toBe(false);
  });
  it('closing resets it', () => {
    const bar = createAddedBar();
    bar.added();
    bar.closed();
    expect(bar.up).toBe(false);
    expect(bar.added()).toBe('show');
  });
});

describe('the Added bar motion, as measured on the reference', () => {
  it('lifts the card by the bar and its gap, in 300 ms', () => {
    expect(BAR.liftPx).toBe(64);
    expect(BAR.liftMs).toBe(300);
  });
  it('fades out in 100 ms and drops the card 150 ms later over 300 ms', () => {
    expect(BAR.fadeOutMs).toBe(100);
    expect(BAR.dropAfterKeyMs).toBe(250);
    expect(BAR.dropMs).toBe(300);
  });
  it('scales in from 92%', () => {
    expect(BAR.scaleFrom).toBe(0.92);
  });
});

describe('dateChip', () => {
  const none = { date: null, time: null, repeat: null };
  // Today is Tuesday 15 Dec 2026.
  const chip = (f: object, format: '12h' | '24h' = '24h') =>
    dateChip({ ...none, ...f }, '2026-12-15', format);
  it('reads Date, muted, while nothing is set', () => {
    expect(chip({})).toEqual({ label: 'Date', tone: 'none' });
  });
  it('Today is green and Tomorrow amber', () => {
    expect(chip({ date: '2026-12-15' })).toEqual({ label: 'Today', tone: 'today' });
    expect(chip({ date: '2026-12-16' })).toEqual({ label: 'Tomorrow', tone: 'tomorrow' });
  });
  it('two to six days ahead is the full weekday, violet', () => {
    expect(chip({ date: '2026-12-19' })).toEqual({ label: 'Saturday', tone: 'week' });
    expect(chip({ date: '2026-12-21' })).toEqual({ label: 'Monday', tone: 'week' });
  });
  it('later dates are plain "26 Dec"', () => {
    expect(chip({ date: '2026-12-26' })).toEqual({ label: '26 Dec', tone: 'far' });
  });
  it('appends the time and the Repeat', () => {
    expect(chip({ date: '2026-12-16', time: '09:00' }).label).toBe('Tomorrow · 09:00');
    expect(chip({ time: '09:00' })).toEqual({ label: '09:00', tone: 'none' });
    const every = { freq: 'day', every: 1, days: null, mode: 'fixed' } as const;
    expect(chip({ repeat: every }).label).toBe('Every day');
  });
});
