import { describe, expect, it } from 'vitest';
import { applyDrag, slideAt } from './sheet-drag';

const g = { openH: 500, full: 760, maxScroll: 400 };

describe('applyDrag (dy > 0 is the finger moving down)', () => {
  it('dragging up lifts the sheet 1:1 from the opening height', () => {
    expect(applyDrag({ v: 500, scroll: 0 }, -100, g)).toEqual({ v: 600, scroll: 0 });
  });
  it('past full the rest of the drag scrolls the content', () => {
    expect(applyDrag({ v: 700, scroll: 0 }, -100, g)).toEqual({ v: 760, scroll: 40 });
  });
  it('the content never scrolls past its end', () => {
    expect(applyDrag({ v: 760, scroll: 390 }, -100, g)).toEqual({ v: 760, scroll: 400 });
  });
  it('dragging down scrolls the content back first, then lowers the sheet', () => {
    expect(applyDrag({ v: 760, scroll: 30 }, 100, g)).toEqual({ v: 690, scroll: 0 });
  });
  it('the sheet never goes below closed', () => {
    expect(applyDrag({ v: 20, scroll: 0 }, 100, g)).toEqual({ v: 0, scroll: 0 });
  });
});

import { releaseTarget } from './sheet-drag';

describe('releaseTarget (velocity > 0 is the finger moving down, px per ms)', () => {
  const rel = (v: number, velocity: number, startV: number, scroll = 0) =>
    releaseTarget({ v, scroll, velocity, startV }, g);

  it('a slow release goes to the nearest stop', () => {
    expect(rel(560, 0, 500)).toEqual({ kind: 'stop', to: 'open' });
    expect(rel(650, 0, 500)).toEqual({ kind: 'stop', to: 'full' });
  });
  it('an upward flick from the opening height goes to full', () => {
    expect(rel(520, -1.5, 500)).toEqual({ kind: 'stop', to: 'full' });
  });
  it('a pull below 45% of the opening height closes', () => {
    expect(rel(200, 0, 500)).toEqual({ kind: 'stop', to: 'closed' });
  });
  it('a downward flick from the opening height closes', () => {
    expect(rel(450, 1.5, 500)).toEqual({ kind: 'stop', to: 'closed' });
  });
  it('a fling from full stops at the opening height, never closes', () => {
    expect(rel(300, 2, 760)).toEqual({ kind: 'stop', to: 'open' });
    expect(rel(100, 0, 760)).toEqual({ kind: 'stop', to: 'open' });
  });
  it('with the content scrolled, release hands over to content momentum', () => {
    expect(rel(760, -1, 760, 120)).toEqual({ kind: 'momentum' });
  });
});

import { easeOut, settleMs, sheetOpacity } from './sheet-drag';

describe('sheetOpacity', () => {
  it('ramps in over the first 30% of the opening height and is solid after', () => {
    expect(sheetOpacity(0, 500)).toBe(0);
    expect(sheetOpacity(75, 500)).toBeCloseTo(0.5);
    expect(sheetOpacity(150, 500)).toBe(1);
    expect(sheetOpacity(500, 500)).toBe(1);
    expect(sheetOpacity(760, 500)).toBe(1);
  });
});

describe('settleMs and easeOut', () => {
  it('a longer move takes longer, within 180..280 ms', () => {
    expect(settleMs(10)).toBe(180);
    expect(settleMs(300)).toBeGreaterThan(180);
    expect(settleMs(5000)).toBe(280);
  });
  it('easeOut runs from 0 to 1 and is fast first', () => {
    expect(easeOut(0)).toBe(0);
    expect(easeOut(1)).toBe(1);
    expect(easeOut(0.5)).toBeGreaterThan(0.5);
  });
});

import { createVelocity } from './sheet-drag';

describe('createVelocity', () => {
  it('is the finger speed over the last 100 ms, px per ms (down is positive)', () => {
    const t = createVelocity();
    t.push(0, 0);
    t.push(10, 50);
    t.push(30, 100);
    expect(t.speed()).toBeCloseTo(0.3);
  });
  it('ignores samples older than 100 ms and is 0 with fewer than two', () => {
    const t = createVelocity();
    expect(t.speed()).toBe(0);
    t.push(0, 0);
    t.push(400, 100);
    t.push(400, 400);
    t.push(400, 450);
    expect(t.speed()).toBe(0);
  });
});

import { decay } from './sheet-drag';

describe('decay', () => {
  it('slows content momentum smoothly and never reverses it', () => {
    expect(decay(1, 0)).toBe(1);
    expect(decay(1, 325)).toBeCloseTo(Math.exp(-1));
    expect(decay(-1, 100)).toBeLessThan(0);
  });
});

describe('slideAt (a settle aims at a stop, not at a number of px)', () => {
  const kbUp = { openH: 500, full: 780, maxScroll: 0 };
  const kbGone = { openH: 180, full: 460, maxScroll: 0 };

  it('slides from closed to the opening height', () => {
    expect(slideAt(0, 'open', 0, kbUp)).toBe(0);
    expect(slideAt(0, 'open', 1, kbUp)).toBe(500);
  });
  it('the keyboard closing mid-slide moves the target with it, so the sheet rests on the bottom', () => {
    expect(slideAt(0, 'open', 1, kbGone)).toBe(180);
  });
  it('a slide never shows more than the sheet has', () => {
    expect(slideAt(780, 'open', 0, kbGone)).toBe(460);
  });
  it('full and closed are stops too', () => {
    expect(slideAt(500, 'full', 1, kbUp)).toBe(780);
    expect(slideAt(500, 'closed', 1, kbUp)).toBe(0);
  });
});
