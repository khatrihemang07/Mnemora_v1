import { type StrokeState, strokeReduce } from '../lib/stroke';

/** The ⌥ Module switcher's highlight: where it stands, where it began, and how many Modules there are. */
export interface Switcher {
  at: number;
  /** The Module that was open when the switcher appeared. */
  origin: number;
  size: number;
}

/** How a switcher ends: ⌥ let go, the window lost focus (both open the highlighted Module), or Esc. */
export type SwitcherEnd = 'release' | 'blur' | 'cancel';

export const openSwitcher = (origin: number, size: number): Switcher => ({
  at: origin,
  origin,
  size,
});

/** The highlight one Module on (`1` is next, towards Settings); it stops at both ends. */
export const walkSwitcher = (s: Switcher, dir: -1 | 1): Switcher => ({
  ...s,
  at: Math.max(0, Math.min(s.size - 1, s.at + dir)),
});

/** The index to open when the switcher ends; null when nothing opens (Esc, or the Module it began on). */
export function endSwitcher(s: Switcher, how: SwitcherEnd): number | null {
  if (how === 'cancel' || s.at === s.origin) return null;
  return s.at;
}

/** One wheel event, as much of it as the switcher needs. */
export interface SwitcherWheel {
  t: number;
  deltaX: number;
  deltaY: number;
  /** `event.deltaMode`: 0 pixels (a trackpad), 1 lines (a notched wheel). */
  deltaMode: number;
  /** `webkitDirectionInvertedFromDevice`: false flips `deltaX` back, so fingers left still mean next. */
  natural?: boolean;
}

/**
 * What a wheel event does to the highlight: each stroke of 14 px (vertical or sideways, down or left
 * is next) moves it one Module; a line-mode wheel moves it one per notch. `stroke` is the stroke
 * reducer's state (`lib/stroke.ts`), threaded through.
 */
export function switcherWheel(
  stroke: StrokeState,
  e: SwitcherWheel,
): { stroke: StrokeState; move: -1 | 0 | 1 } {
  const sideways = Math.abs(e.deltaX) > Math.abs(e.deltaY);
  const d = sideways ? (e.natural === false ? -e.deltaX : e.deltaX) : e.deltaY;
  if (e.deltaMode === 1) return { stroke, move: d > 0 ? 1 : d < 0 ? -1 : 0 };
  const r = strokeReduce(stroke, { kind: 'wheel', t: e.t, delta: d, skipMomentum: true });
  return { stroke: r.state, move: r.commit };
}
