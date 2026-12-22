import { describe, expect, it } from 'vitest';
import { initialStroke } from '../lib/stroke';
import {
  endModel,
  endSwitcher,
  initialModel,
  type ModelWheel,
  modelKeyup,
  modelPhase,
  modelWheel,
  openSwitcher,
  type SwitcherModel,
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

describe('the switcher model: opening', () => {
  const w = (t: number, deltaY: number, extra: Partial<ModelWheel> = {}): ModelWheel => ({
    t,
    deltaX: 0,
    deltaY,
    deltaMode: 0,
    alt: true,
    at: 2,
    size: 7,
    allowed: true,
    ...extra,
  });
  const feed = (m: SwitcherModel, events: ModelWheel[]) => {
    let model = m;
    let last = modelWheel(model, events[0] as ModelWheel);
    for (const e of events) {
      last = modelWheel(model, e);
      model = last.model;
    }
    return { model, last };
  };

  it('opens on the first ⌥ + wheel and claims it; ⌥ alone shows nothing', () => {
    const r = modelWheel(initialModel(), w(0, 3));
    expect(r.model.open).toEqual({ at: 2, origin: 2, size: 7 });
    expect(r.claim).toBe(true);
    expect(modelKeyup(initialModel()).model.open).toBeNull();
  });

  it('keeps a native began that arrived just before the opening event', () => {
    // An old stroke that has already stepped, then a native began, then the first ⌥ wheel events.
    let m = modelWheel(initialModel(), w(300, 20, { alt: false })).model;
    m = modelWheel(m, w(396, 1, { alt: false })).model;
    m = modelPhase(m, { t: 400, phase: 'began', momentum: 'none' });
    const { model } = feed(m, [w(402, 8), w(418, 8)]);
    expect(model.open?.at).toBe(3);
  });

  it('does not open on momentum: native momentum active', () => {
    let m = modelPhase(initialModel(), { t: 0, phase: 'ended', momentum: 'none' });
    m = modelPhase(m, { t: 1, phase: 'none', momentum: 'began' });
    const r = modelWheel(m, w(20, 20));
    expect(r.model.open).toBeNull();
    expect(r.claim).toBe(false);
  });

  it('does not open on momentum: a heuristic tail coasting when ⌥ goes down', () => {
    let m = initialModel();
    let d = 30;
    for (let i = 0; i < 12; i++) {
      m = modelWheel(m, w(i * 16, d, { alt: false })).model;
      d *= 0.7;
    }
    const r = modelWheel(m, w(12 * 16, d));
    expect(r.model.open).toBeNull();
    expect(r.claim).toBe(false);
  });

  it('does not open while something modal is open or a field has the focus', () => {
    expect(modelWheel(initialModel(), w(0, 30, { allowed: false })).model.open).toBeNull();
  });

  it('does not open when the current Module is unknown', () => {
    expect(modelWheel(initialModel(), w(0, 30, { at: -1 })).model.open).toBeNull();
  });
});

describe('the switcher model: spent until ⌥ is released', () => {
  const w = (t: number, deltaY: number, alt = true): ModelWheel => ({
    t,
    deltaX: 0,
    deltaY,
    deltaMode: 0,
    alt,
    at: 2,
    size: 7,
    allowed: true,
  });
  const open = () => modelWheel(initialModel(), w(0, 3)).model;

  it('Esc cancels, opens nothing, and the next ⌥ + wheel does not reopen it', () => {
    const ended = endModel(open(), 'cancel');
    expect(ended.to).toBeNull();
    expect(ended.model.open).toBeNull();
    const again = modelWheel(ended.model, w(500, 30));
    expect(again.model.open).toBeNull();
    expect(again.claim).toBe(false);
  });

  it('a blur commits, and it stays shut until ⌥ goes up', () => {
    const moved = modelWheel(open(), w(16, 30)).model;
    const ended = endModel(moved, 'blur');
    expect(ended.to).toBe(3);
    expect(modelWheel(ended.model, w(900, 30)).model.open).toBeNull();
  });

  it('⌥ released and pressed again opens it afresh', () => {
    const ended = endModel(open(), 'cancel');
    const released = modelKeyup(ended.model).model;
    expect(modelWheel(released, w(900, 30)).model.open).not.toBeNull();
  });

  it('an event without ⌥ clears it too (the keyup was missed)', () => {
    const ended = endModel(open(), 'blur');
    const plain = modelWheel(ended.model, w(900, 2, false)).model;
    expect(modelWheel(plain, w(1500, 30)).model.open).not.toBeNull();
  });

  it('releasing ⌥ opens the highlighted Module, a wheel without ⌥ does the same', () => {
    const moved = modelWheel(open(), w(16, 30)).model;
    expect(modelKeyup(moved).to).toBe(3);
    const lost = modelWheel(moved, w(40, 0, false));
    expect(lost.to).toBe(3);
    expect(lost.model.open).toBeNull();
  });
});
