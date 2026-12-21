import { describe, expect, it } from 'vitest';
import {
  COMMITTED_GAP_MS,
  initialStroke,
  NATIVE_RACE_MS,
  type NativePhase,
  STROKE_COMMIT_PX,
  type StrokeInput,
  type StrokeState,
  strokeReduce,
} from './stroke';

const wheel = (t: number, delta: number): StrokeInput => ({ kind: 'wheel', t, delta });
const phase = (t: number, p: NativePhase, momentum: NativePhase = 'none'): StrokeInput => ({
  kind: 'phase',
  t,
  phase: p,
  momentum,
});

/** Feeds the inputs in order; returns the final state and every result. */
function run(inputs: StrokeInput[], from: StrokeState = initialStroke()) {
  let state = from;
  const out = inputs.map((i) => {
    const r = strokeReduce(state, i);
    state = r.state;
    return r;
  });
  return { state, out };
}

describe('stroke reducer: heuristic (the browser, a mouse)', () => {
  it('commits one step once the travel reaches 14 px, towards where it moved', () => {
    const { out } = run([wheel(0, 5), wheel(16, 5), wheel(32, 5)]);
    expect(out.map((r) => r.commit)).toEqual([0, 0, 1]);
    expect(STROKE_COMMIT_PX).toBe(14);
    expect(run([wheel(0, -8), wheel(16, -8)]).out[1]?.commit).toBe(-1);
  });

  it('does not commit under 14 px', () => {
    const { out } = run([wheel(0, 4), wheel(16, 4), wheel(32, 4)]);
    expect(out.every((r) => r.commit === 0)).toBe(true);
  });

  it('commits once: the rest of the stroke, momentum included, does nothing', () => {
    const inputs = [wheel(0, 20)];
    for (let i = 1; i < 30; i++) inputs.push(wheel(i * 16, Math.max(1, 20 - i)));
    const { out } = run(inputs);
    expect(out.filter((r) => r.commit !== 0)).toHaveLength(1);
    expect(out.slice(1).every((r) => !r.fresh)).toBe(true);
  });

  it('starts a new stroke after a gap of more than 60 ms', () => {
    const { out, state } = run([wheel(0, 20), wheel(16, 5), wheel(400, 20)]);
    expect(out[2]?.fresh).toBe(true);
    expect(out[2]?.commit).toBe(1);
    expect(state.committed).toBe(true);
  });

  it('keeps one stroke across a 60 ms pause exactly', () => {
    const { out } = run([wheel(0, 3), wheel(60, 3)]);
    expect(out[1]?.fresh).toBe(false);
  });

  it('starts a new stroke on a renewed push: two falling deltas, then one over 1.3x and 4 px', () => {
    const { out } = run([wheel(0, 20), wheel(16, 12), wheel(32, 8), wheel(48, 6), wheel(64, 30)]);
    expect(out[4]?.fresh).toBe(true);
    expect(out[3]?.fresh).toBe(false);
  });

  it('does not split a stroke on a small wobble', () => {
    const { out } = run([wheel(0, 8), wheel(16, 5), wheel(32, 3), wheel(48, 4)]);
    expect(out[3]?.fresh).toBe(false);
  });

  it('does not commit towards a direction that has no neighbour, and keeps the stroke open', () => {
    const r = strokeReduce(initialStroke(), {
      kind: 'wheel',
      t: 0,
      delta: 30,
      allow: { neg: true, pos: false },
    });
    expect(r.commit).toBe(0);
    expect(r.state.committed).toBe(false);
    expect(r.state.travel).toBe(30);
  });

  it('flags momentum: a long run of shrinking deltas well under the peak', () => {
    const inputs = [wheel(0, 40)];
    let d = 40;
    for (let i = 1; i <= 12; i++) {
      d *= 0.7;
      inputs.push(wheel(i * 16, d));
    }
    const { out } = run(inputs);
    expect(out[1]?.momentum).toBe(false);
    expect(out[12]?.momentum).toBe(true);
  });
});

describe('stroke reducer: a stall after the commit (heuristic)', () => {
  it('a 69 ms stall inside a stroke that already stepped is not a new stroke', () => {
    const { out } = run([wheel(0, 10), wheel(16, 10), wheel(32, 8), wheel(101, 6), wheel(117, 5)]);
    expect(out[1]?.commit).toBe(1);
    expect(out[3]?.fresh).toBe(false);
    expect(out.filter((r) => r.commit !== 0)).toHaveLength(1);
  });

  it('a stroke that has not committed keeps the 60 ms rule', () => {
    const { out } = run([wheel(0, 3), wheel(16, 3), wheel(85, 3)]);
    expect(out[2]?.fresh).toBe(true);
  });

  it('after the commit a longer quiet does start a new stroke', () => {
    const { out } = run([wheel(0, 10), wheel(16, 10), wheel(16 + COMMITTED_GAP_MS + 1, 10)]);
    expect(out[2]?.fresh).toBe(true);
  });

  it('a renewed push after the commit still starts one at once', () => {
    const { out } = run([wheel(0, 20), wheel(16, 12), wheel(32, 8), wheel(48, 6), wheel(64, 30)]);
    expect(out[4]?.fresh).toBe(true);
  });
});

describe('stroke reducer: a native began after the previous stroke ended', () => {
  it('always starts a new stroke, even within the race window of the first stroke’s start', () => {
    const { out } = run([
      phase(0, 'began'),
      wheel(1, 10),
      wheel(5, 10),
      phase(20, 'ended'),
      phase(21, 'none', 'began'),
      phase(40, 'began'),
      wheel(45, 10),
      wheel(50, 10),
    ]);
    expect(out[2]?.commit).toBe(1);
    expect(out[6]?.fresh).toBe(true);
    expect(out[7]?.commit).toBe(1);
  });

  it('still treats a began right after a DOM-first stroke start as the same stroke', () => {
    const { out } = run([wheel(0, 8), phase(10, 'began'), wheel(20, 8)]);
    expect(out[2]?.fresh).toBe(false);
    expect(out[2]?.commit).toBe(1);
  });

  it('a stroke commits in each of two back-to-back strokes at 50, 150 and 220 ms gaps', () => {
    for (const gap of [50, 150, 220]) {
      const events: StrokeInput[] = [phase(0, 'began')];
      for (let i = 0; i < 8; i++) events.push(wheel(1 + i * 4, 15));
      events.push(phase(40, 'ended'));
      const t = 33 + gap;
      events.push(phase(t, 'began'));
      for (let i = 0; i < 8; i++) events.push(wheel(t + 1 + i * 4, 15));
      const { out } = run(events);
      expect(
        out.filter((r) => r.commit !== 0),
        `gap ${gap}`,
      ).toHaveLength(2);
    }
  });
});

describe('stroke reducer: native phases (the Mac app)', () => {
  it('a native began starts a new stroke on the next wheel event, however small the gap', () => {
    const { out } = run([
      wheel(0, 20),
      wheel(16, 4),
      wheel(60, 4),
      phase(80, 'began'),
      wheel(84, 20),
    ]);
    expect(out[4]?.fresh).toBe(true);
    expect(out[4]?.commit).toBe(1);
  });

  it('with phases live, a pause inside the stroke is not a new stroke', () => {
    const { out } = run([phase(0, 'began'), wheel(1, 3), phase(2, 'changed'), wheel(120, 3)]);
    expect(out[3]?.fresh).toBe(false);
  });

  it('with phases live, a renewed push without a began is not a new stroke either', () => {
    const { out } = run([
      phase(0, 'began'),
      wheel(1, 20),
      wheel(17, 12),
      wheel(33, 8),
      wheel(49, 6),
      wheel(65, 30),
    ]);
    expect(out[5]?.fresh).toBe(false);
  });

  it('a began that lands a few ms after the stroke’s first wheel event is the same stroke', () => {
    const { out } = run([wheel(0, 8), phase(NATIVE_RACE_MS - 1, 'began'), wheel(30, 8)]);
    expect(out[0]?.fresh).toBe(true);
    expect(out[2]?.fresh).toBe(false);
    expect(out[2]?.commit).toBe(1);
  });

  it('a began later than that is a new stroke', () => {
    const { out } = run([wheel(0, 8), phase(NATIVE_RACE_MS + 10, 'began'), wheel(70, 8)]);
    expect(out[2]?.fresh).toBe(true);
    expect(out[2]?.commit).toBe(0);
  });

  it('momentum phases mark the wheel events as momentum, a began clears it', () => {
    const { out } = run([
      phase(0, 'began'),
      wheel(1, 10),
      phase(30, 'ended'),
      phase(31, 'none', 'began'),
      wheel(40, 4),
      phase(300, 'began'),
      wheel(301, 4),
    ]);
    expect(out[1]?.momentum).toBe(false);
    expect(out[4]?.momentum).toBe(true);
    expect(out[6]?.momentum).toBe(false);
  });

  it('falls back to the heuristic when no phase has arrived for a while (a mouse)', () => {
    const { out } = run([phase(0, 'began'), wheel(1, 3), wheel(1000, 3)]);
    expect(out[2]?.fresh).toBe(true);
  });
});

describe('stroke reducer: leaving momentum out (the Module switcher)', () => {
  const skip = (t: number, delta: number): StrokeInput => ({
    kind: 'wheel',
    t,
    delta,
    skipMomentum: true,
  });

  it('native: events after the momentum began add no travel and never commit', () => {
    const { out, state } = run([
      phase(0, 'began'),
      skip(1, 5),
      phase(30, 'ended'),
      phase(31, 'none', 'began'),
      skip(40, 5),
      skip(56, 5),
      skip(72, 5),
    ]);
    expect(out.every((r) => r.commit === 0)).toBe(true);
    expect(state.travel).toBe(5);
  });

  it('heuristic: the shrinking tail of a short stroke does not reach 14 px', () => {
    const inputs: StrokeInput[] = [skip(0, 4)];
    let d = 3.9;
    for (let i = 1; i <= 14; i++) {
      d *= 0.8;
      inputs.push(skip(i * 16, d));
    }
    const { out, state } = run(inputs);
    expect(out.every((r) => r.commit === 0)).toBe(true);
    expect(state.travel).toBeLessThan(STROKE_COMMIT_PX);
  });

  it('still commits on finger travel before any momentum', () => {
    expect(run([skip(0, 8), skip(16, 8)]).out[1]?.commit).toBe(1);
  });

  it('without the option momentum still counts (tabs)', () => {
    const { out } = run([
      phase(0, 'began'),
      wheel(1, 5),
      phase(31, 'none', 'began'),
      wheel(40, 5),
      wheel(56, 5),
    ]);
    expect(out[4]?.commit).toBe(1);
  });
});
