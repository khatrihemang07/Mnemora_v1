import { describe, expect, it } from 'vitest';
import {
  beganDeep,
  fullPosition,
  openingHeight,
  scrimOpacity,
  settleDecision,
  shouldFollowMarker,
  shouldStopAtMarker,
} from './sheet-motion';

const H = 800;

describe('openingHeight', () => {
  it('fit is the content height, capped at 0.62 of the viewport', () => {
    expect(openingHeight('fit', H, 300)).toBe(300);
    expect(openingHeight('fit', H, 2000)).toBeCloseTo(496);
  });
  it('a number is a fraction of the viewport, capped by the content', () => {
    expect(openingHeight(0.5, H, 2000)).toBe(400);
    expect(openingHeight(0.5, H, 250)).toBe(250);
  });
  it('a callback decides, then content and the minimum clamp it', () => {
    expect(openingHeight((vh, ch) => vh - ch, H, 600)).toBe(200);
    expect(openingHeight(() => 5000, H, 600)).toBe(600);
    expect(openingHeight(() => 10, H, 600)).toBe(120);
  });
  it('a sheet shorter than the minimum opens at its content', () => {
    expect(openingHeight('fit', H, 80)).toBe(80);
    expect(openingHeight(() => 10, H, 80)).toBe(80);
  });
});

describe('fullPosition', () => {
  it('is the viewport less the sticky cap, never past the end of the content', () => {
    expect(fullPosition(H, 2000, 40)).toBe(760);
    expect(fullPosition(H, 500, 40)).toBe(500);
  });
});

describe('beganDeep', () => {
  it('is true only when the touch starts below the opening marker', () => {
    expect(beganDeep(300, 300)).toBe(false);
    expect(beganDeep(304, 300)).toBe(false);
    expect(beganDeep(305, 300)).toBe(true);
    expect(beganDeep(100, 300)).toBe(false);
  });
});

describe('settleDecision', () => {
  const base = { openH: 400, full: 760, deep: false, touching: false };
  it('waits while a finger is down', () => {
    expect(settleDecision({ ...base, v: 50, touching: true })).toBe('stay');
  });
  it('closes below 45% of the opening height for a gesture that began at the marker', () => {
    expect(settleDecision({ ...base, v: 180 })).toBe('close');
    expect(settleDecision({ ...base, v: 0 })).toBe('close');
  });
  it('never closes a gesture that began deeper: it returns to the opening height', () => {
    expect(settleDecision({ ...base, v: 100, deep: true })).toBe('open');
  });
  it('springs back to the opening height from between 45% and the marker', () => {
    expect(settleDecision({ ...base, v: 200 })).toBe('open');
    expect(settleDecision({ ...base, v: 390 })).toBe('open');
  });
  it('stays at the opening height and at full', () => {
    expect(settleDecision({ ...base, v: 400 })).toBe('stay');
    expect(settleDecision({ ...base, v: 760 })).toBe('stay');
    expect(settleDecision({ ...base, v: 900 })).toBe('stay');
  });
  it('settles between the two on the nearer', () => {
    expect(settleDecision({ ...base, v: 500 })).toBe('open');
    expect(settleDecision({ ...base, v: 600 })).toBe('full');
  });
});

describe('shouldStopAtMarker', () => {
  const base = { deep: true, touching: false, opening: false, closing: false, v: 200, openH: 400 };
  it('stops a fling that coasts past the marker', () => {
    expect(shouldStopAtMarker(base)).toBe(true);
  });
  it('leaves everything else alone', () => {
    expect(shouldStopAtMarker({ ...base, deep: false })).toBe(false);
    expect(shouldStopAtMarker({ ...base, touching: true })).toBe(false);
    expect(shouldStopAtMarker({ ...base, opening: true })).toBe(false);
    expect(shouldStopAtMarker({ ...base, closing: true })).toBe(false);
    expect(shouldStopAtMarker({ ...base, v: 399.5 })).toBe(false);
  });
});

describe('scrimOpacity', () => {
  it('follows progress to the opening height', () => {
    expect(scrimOpacity(0, 400)).toBe(0);
    expect(scrimOpacity(200, 400)).toBe(0.5);
    expect(scrimOpacity(900, 400)).toBe(1);
    expect(scrimOpacity(10, 0)).toBe(1);
  });
});

describe('shouldFollowMarker', () => {
  const rest = {
    move: true,
    opening: false,
    closing: false,
    pinned: false,
    touching: false,
    scrolling: false,
    v: 400,
    oldOpenH: 400,
  };
  it('follows the marker for a sheet resting on it', () => {
    expect(shouldFollowMarker(rest)).toBe(true);
    expect(shouldFollowMarker({ ...rest, v: 404 })).toBe(true);
  });
  it('never moves a sheet that is in motion or not resting on the marker', () => {
    expect(shouldFollowMarker({ ...rest, touching: true })).toBe(false);
    expect(shouldFollowMarker({ ...rest, scrolling: true })).toBe(false);
    expect(shouldFollowMarker({ ...rest, opening: true })).toBe(false);
    expect(shouldFollowMarker({ ...rest, closing: true })).toBe(false);
    expect(shouldFollowMarker({ ...rest, pinned: true })).toBe(false);
    expect(shouldFollowMarker({ ...rest, move: false })).toBe(false);
    expect(shouldFollowMarker({ ...rest, v: 700 })).toBe(false);
  });
});
