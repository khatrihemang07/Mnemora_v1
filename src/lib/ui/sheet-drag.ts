/**
 * The pure rules of the phone Sheet's finger tracking (see sheet-scroller.ts). Positions: `v` is how
 * much of the sheet shows (0 closed, `openH` at the opening height, `full` at full); `scroll` is the
 * content's scroll offset inside a sheet that is full.
 */

export interface DragGeometry {
  openH: number;
  full: number;
  maxScroll: number;
}

export interface DragState {
  v: number;
  scroll: number;
}

/** One finger step (`dy` > 0 is the finger moving down): the sheet follows 1:1, the content takes what is left. */
export function applyDrag(s: DragState, dy: number, g: DragGeometry): DragState {
  if (dy < 0) {
    const lift = Math.min(-dy, Math.max(0, g.full - s.v));
    const rest = -dy - lift;
    return { v: s.v + lift, scroll: Math.min(g.maxScroll, s.scroll + rest) };
  }
  const back = Math.min(dy, s.scroll);
  const lower = dy - back;
  return { v: Math.max(0, s.v - lower), scroll: s.scroll - back };
}

/** How far ahead a release's speed is projected when picking a stop, in ms. */
export const PROJECT_MS = 160;
/** Below this share of the opening height a released sheet closes. */
export const CLOSE_AT = 0.45;
/** A gesture that began within this many px of the opening height (or lower) may close the sheet. */
const BEGAN_AT_OPEN_PX = 4;

export type Release = { kind: 'stop'; to: Stop } | { kind: 'momentum' };

/**
 * Where a released sheet goes: the nearest of closed, opening and full to where it is heading
 * (position plus speed). Only a gesture that began at or below the opening height can close; a fling
 * from full stops at the opening height. A scrolled content carries its own momentum instead.
 */
export function releaseTarget(
  r: { v: number; scroll: number; velocity: number; startV: number },
  g: DragGeometry,
): Release {
  if (r.scroll > 0) return { kind: 'momentum' };
  const projected = r.v - r.velocity * PROJECT_MS;
  const mayClose = r.startV <= g.openH + BEGAN_AT_OPEN_PX;
  if (mayClose && projected <= g.openH * CLOSE_AT) return { kind: 'stop', to: 'closed' };
  if (projected <= g.openH) return { kind: 'stop', to: 'open' };
  return { kind: 'stop', to: projected - g.openH < g.full - projected ? 'open' : 'full' };
}

/** Where the sheet can come to rest: closed, the opening height or full. */
export type Stop = 'closed' | 'open' | 'full';

export function stopHeight(stop: Stop, g: DragGeometry): number {
  return stop === 'closed' ? 0 : stop === 'open' ? g.openH : g.full;
}

/**
 * How much shows at progress `t` (0..1) of a settle from `from` to `stop`. The stop is read from the
 * geometry of this very frame: the keyboard closing mid-slide moves the target with it.
 */
export function slideAt(from: number, stop: Stop, t: number, g: DragGeometry): number {
  return Math.min(g.full, from + (stopHeight(stop, g) - from) * easeOut(t));
}

/** Opacity of the sheet while it moves: a brief ramp over the first part of the opening height, then solid. */
export function sheetOpacity(v: number, openH: number): number {
  return Math.min(1, Math.max(0, v / Math.max(1, openH * 0.3)));
}

/** How long a settle of `dist` px takes, in ms. */
export function settleMs(dist: number): number {
  return Math.round(Math.min(280, Math.max(180, 160 + Math.abs(dist) * 0.2)));
}

/** Cubic ease-out over t in 0..1. */
export function easeOut(t: number): number {
  return 1 - (1 - t) ** 3;
}

/** Finger speed from the touch samples of the last 100 ms (`y` in px, `t` in ms; down is positive). */
export function createVelocity() {
  let samples: { y: number; t: number }[] = [];
  return {
    push(y: number, t: number) {
      samples.push({ y, t });
      samples = samples.filter((s) => t - s.t <= 100);
    },
    speed(): number {
      const a = samples[0];
      const b = samples[samples.length - 1];
      if (!a || !b || b.t === a.t) return 0;
      return (b.y - a.y) / (b.t - a.t);
    },
    reset() {
      samples = [];
    },
  };
}

/** Content momentum after a release: speed (px/ms) after `dt` ms of friction. */
export function decay(speed: number, dt: number): number {
  return speed * Math.exp(-dt / 325);
}
