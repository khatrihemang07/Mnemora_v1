import { describe, expect, it } from 'vitest';
import { createTrackpadSwipe } from './trackpad-swipe';

const ev = (deltaX: number, t: number, deltaY = 0, shiftKey = false, natural?: boolean) => ({
  deltaX,
  deltaY,
  shiftKey,
  t,
  natural,
});

describe('trackpad swipe', () => {
  it('commits once the sideways travel passes the threshold', () => {
    const s = createTrackpadSwipe({ threshold: 50, quietMs: 150 });
    expect(s.feed(ev(20, 0))).toBe(0);
    expect(s.feed(ev(20, 10))).toBe(0);
    expect(s.feed(ev(20, 20))).toBe(1);
  });

  it('reads positive as next (1) and negative as previous (-1)', () => {
    const s = createTrackpadSwipe({ threshold: 50, quietMs: 150 });
    expect(s.feed(ev(-60, 0))).toBe(-1);
  });

  it('commits once per gesture: momentum is ignored until a quiet gap', () => {
    const s = createTrackpadSwipe({ threshold: 50, quietMs: 150 });
    expect(s.feed(ev(60, 0))).toBe(1);
    for (let t = 16; t < 800; t += 16) expect(s.feed(ev(40, t))).toBe(0);
    expect(s.feed(ev(60, 1100))).toBe(1);
  });

  it('starts over after a quiet gap with the travel forgotten', () => {
    const s = createTrackpadSwipe({ threshold: 50, quietMs: 150 });
    expect(s.feed(ev(30, 0))).toBe(0);
    expect(s.feed(ev(30, 400))).toBe(0);
    expect(s.feed(ev(30, 410))).toBe(1);
  });

  it('restarts the travel when the direction reverses', () => {
    const s = createTrackpadSwipe({ threshold: 50, quietMs: 150 });
    expect(s.feed(ev(40, 0))).toBe(0);
    expect(s.feed(ev(-40, 10))).toBe(0);
    expect(s.feed(ev(-20, 20))).toBe(-1);
  });

  it('ignores vertical-dominant and shift-scroll events', () => {
    const s = createTrackpadSwipe({ threshold: 50, quietMs: 150 });
    expect(s.feed(ev(80, 0, 100))).toBe(0);
    expect(s.feed(ev(80, 10, 0, true))).toBe(0);
    expect(s.feed(ev(0, 20, 120))).toBe(0);
  });

  it('follows the fingers whatever the scroll setting: with natural scrolling off the sign flips', () => {
    const s = createTrackpadSwipe({ threshold: 50, quietMs: 150 });
    expect(s.feed(ev(-60, 0, 0, false, false))).toBe(1);
    expect(s.feed(ev(60, 1000, 0, false, false))).toBe(-1);
    expect(s.feed(ev(60, 2000, 0, false, true))).toBe(1);
  });
});
