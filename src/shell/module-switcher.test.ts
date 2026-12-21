import { describe, expect, it } from 'vitest';
import { initialStroke } from '../lib/stroke';
import {
  endSwitcher,
  openSwitcher,
  type SwitcherWheel,
  switcherWheel,
  walkSwitcher,
} from './module-switcher';

describe('walkSwitcher', () => {
  it('opens on the current Module', () => {
    expect(openSwitcher(2, 7)).toEqual({ at: 2, origin: 2, size: 7 });
  });
  it('moves one Module per step: positive is next', () => {
    const s = openSwitcher(2, 7);
    expect(walkSwitcher(s, 1).at).toBe(3);
    expect(walkSwitcher(s, -1).at).toBe(1);
  });
  it('clamps at both ends and never wraps', () => {
    expect(walkSwitcher(openSwitcher(6, 7), 1).at).toBe(6);
    expect(walkSwitcher(openSwitcher(0, 7), -1).at).toBe(0);
  });
});

describe('endSwitcher', () => {
  const at3 = walkSwitcher(openSwitcher(2, 7), 1);
  it('release opens the highlighted Module', () => {
    expect(endSwitcher(at3, 'release')).toBe(3);
  });
  it('window blur commits like a release', () => {
    expect(endSwitcher(at3, 'blur')).toBe(3);
  });
  it('Esc cancels', () => {
    expect(endSwitcher(at3, 'cancel')).toBeNull();
  });
  it('releasing on the Module you started on goes nowhere', () => {
    expect(endSwitcher(openSwitcher(2, 7), 'release')).toBeNull();
  });
});

describe('switcherWheel', () => {
  const ev = (t: number, deltaY: number, extra: Partial<SwitcherWheel> = {}): SwitcherWheel => ({
    t,
    deltaX: 0,
    deltaY,
    deltaMode: 0,
    ...extra,
  });

  it('a stroke of 14 px moves the highlight once; the rest of the stroke does not', () => {
    let stroke = initialStroke();
    const moves: number[] = [];
    for (let i = 0; i < 20; i++) {
      const r = switcherWheel(stroke, ev(i * 16, 10));
      stroke = r.stroke;
      moves.push(r.move);
    }
    expect(moves.filter((m) => m !== 0)).toEqual([1]);
  });

  it('down (positive deltaY) is next, up is previous', () => {
    expect(switcherWheel(initialStroke(), ev(0, 20)).move).toBe(1);
    expect(switcherWheel(initialStroke(), ev(0, -20)).move).toBe(-1);
  });

  it('sideways counts too: left (positive deltaX, natural) is next', () => {
    expect(switcherWheel(initialStroke(), ev(0, 0, { deltaX: 20 })).move).toBe(1);
    expect(switcherWheel(initialStroke(), ev(0, 0, { deltaX: -20 })).move).toBe(-1);
  });

  it('with natural scrolling off, sideways is flipped back so left still means next', () => {
    expect(switcherWheel(initialStroke(), ev(0, 0, { deltaX: -20, natural: false })).move).toBe(1);
  });

  it('a second stroke after a pause moves again', () => {
    const a = switcherWheel(initialStroke(), ev(0, 20));
    const b = switcherWheel(a.stroke, ev(300, 20));
    expect(b.move).toBe(1);
  });

  it('a notched wheel in lines: one notch, one Module, however small the delta', () => {
    let stroke = initialStroke();
    const a = switcherWheel(stroke, ev(0, 1, { deltaMode: 1 }));
    stroke = a.stroke;
    const b = switcherWheel(stroke, ev(10, 1, { deltaMode: 1 }));
    const c = switcherWheel(b.stroke, ev(20, -3, { deltaMode: 1 }));
    expect([a.move, b.move, c.move]).toEqual([1, 1, -1]);
  });

  it('under 14 px a stroke moves nothing', () => {
    expect(switcherWheel(initialStroke(), ev(0, 6)).move).toBe(0);
  });

  it('momentum after the lift never moves the highlight', () => {
    let stroke = initialStroke();
    let moves = 0;
    // A short push of 6 px, then a long shrinking tail that would add up to far more over time.
    for (let i = 0; i < 3; i++) {
      const r = switcherWheel(stroke, ev(i * 16, 2));
      stroke = r.stroke;
      moves += Math.abs(r.move);
    }
    let d = 2.7;
    for (let i = 3; i < 30; i++) {
      d *= 0.7;
      const r = switcherWheel(stroke, ev(i * 16, d));
      stroke = r.stroke;
      moves += Math.abs(r.move);
    }
    expect(moves).toBe(0);
  });
});
