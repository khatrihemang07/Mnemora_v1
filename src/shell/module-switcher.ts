import { initialStroke, type PhaseMessage, type StrokeState, strokeReduce } from '../lib/stroke';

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
 * What a wheel event does to the highlight: each stroke of `STROKE_COMMIT_PX` (vertical or sideways, down or left
 * is next) moves it one Module; a line-mode wheel moves it one per notch. `stroke` is the stroke
 * reducer's state (`lib/stroke.ts`), threaded through.
 */
export function switcherWheel(
  stroke: StrokeState,
  e: SwitcherWheel,
): { stroke: StrokeState; move: -1 | 0 | 1; momentum: boolean } {
  const sideways = Math.abs(e.deltaX) > Math.abs(e.deltaY);
  const d = sideways ? (e.natural === false ? -e.deltaX : e.deltaX) : e.deltaY;
  if (e.deltaMode === 1) return { stroke, move: d > 0 ? 1 : d < 0 ? -1 : 0, momentum: false };
  const r = strokeReduce(stroke, { kind: 'wheel', t: e.t, delta: d, skipMomentum: true });
  return { stroke: r.state, move: r.commit, momentum: r.momentum };
}

/**
 * Everything the switcher remembers: the stroke reducer's state (fed by every wheel event and
 * native phase, open or not, so a `began` that just arrived or a coasting scroll is known when ⌥
 * goes down), the open highlight, and whether it is spent until ⌥ is released.
 */
export interface SwitcherModel {
  stroke: StrokeState;
  open: Switcher | null;
  /** Esc or a window blur ended it: it does not reopen until ⌥ has been released and pressed again. */
  spent: boolean;
}

export const initialModel = (): SwitcherModel => ({
  stroke: initialStroke(),
  open: null,
  spent: false,
});

/** A native scroll phase arrived (`t` on the wheel events' clock). */
export function modelPhase(m: SwitcherModel, p: PhaseMessage & { t: number }): SwitcherModel {
  return { ...m, stroke: strokeReduce(m.stroke, { kind: 'phase', ...p }).state };
}

/** One wheel event with what the switcher needs to know about the app at that moment. */
export interface ModelWheel extends SwitcherWheel {
  /** ⌥ is held. */
  alt: boolean;
  /** The index of the Module that is open now, -1 when unknown. */
  at: number;
  /** How many Modules there are. */
  size: number;
  /** Nothing modal is open and no text field has the focus. */
  allowed: boolean;
}

export interface ModelStep {
  model: SwitcherModel;
  /** The event is the switcher's (the caller cancels its default). */
  claim: boolean;
  /** The Module index to open when this event ended the switcher (⌥ went up unseen); null for none. */
  to: number | null;
}

/**
 * A wheel event. It opens the switcher only on a fresh ⌥ + wheel that is not momentum (a plain
 * scroll still coasting when ⌥ goes down does not open it) and not while it is spent. An event
 * without ⌥ ends an open switcher as a release and clears the spent state.
 */
export function modelWheel(m: SwitcherModel, e: ModelWheel): ModelStep {
  const r = switcherWheel(m.stroke, e);
  const model = { ...m, stroke: r.stroke };
  if (!e.alt) {
    const ended = model.open ? endModel(model, 'release') : { model, to: null };
    return { model: { ...ended.model, spent: false }, claim: false, to: ended.to };
  }
  if (model.spent) return { model, claim: false, to: null };
  let open = model.open;
  if (!open) {
    if (!e.allowed || e.at < 0 || r.momentum) return { model, claim: false, to: null };
    open = openSwitcher(e.at, e.size);
  }
  if (r.move !== 0) open = walkSwitcher(open, r.move);
  return { model: { ...model, open }, claim: true, to: null };
}

/** The switcher ends; Esc and a blur leave it spent until ⌥ is released. */
export function endModel(
  m: SwitcherModel,
  how: SwitcherEnd,
): { model: SwitcherModel; to: number | null } {
  if (!m.open) return { model: m, to: null };
  return {
    model: { ...m, open: null, spent: how !== 'release' },
    to: endSwitcher(m.open, how),
  };
}

/** ⌥ went up: an open switcher is released, and the spent state is over. */
export function modelKeyup(m: SwitcherModel): { model: SwitcherModel; to: number | null } {
  const ended = endModel(m, 'release');
  return { model: { ...ended.model, spent: false }, to: ended.to };
}
