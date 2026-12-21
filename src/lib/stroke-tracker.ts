import { initialStroke, type PhaseMessage, type StrokeState, strokeReduce } from './stroke';

/**
 * The one place a window's two-finger strokes are followed. A window has exactly one wheel stream
 * and one scroll-phase stream, so one tracker owns the stroke (where it began, whether it has
 * stepped, a step a new stroke queued while the page was settling) and the pagers on screen only
 * register as targets: they are told to follow the fingers, to step or to spring back. A page that
 * remounts for a step just registers again under the same `id`: the stroke in flight, its
 * committed flag and any queued step live here, so nothing is lost or taken twice. No DOM in here.
 */

/** The wheel going quiet for this long ends a stroke that has not travelled far enough: it springs back. */
export const QUIET_MS = 120;
/** A step waits at most this long for the page that remounts for it to register. */
export const REMOUNT_MS = 1500;
/** A wheel in lines (a notched mouse) counts this many px per line. */
const LINE_PX = 16;
/** The stroke's first px decide its axis: below this much travel it is undecided. */
const AXIS_PX = 4;

/** A surface that moves between tabs. */
export interface StrokeTarget<E = unknown> {
  /** The same on every instance of a page that remounts for a step. */
  id?: string;
  /** How specific this target is for the wheel event's element (deeper is more), or false when it does not own it. */
  owns(element: unknown): number | false;
  neighbours(): { prev: boolean; next: boolean };
  /** Leave this stroke alone (a dialog, a text field, a sideways scroller)? Asked once per stroke. */
  blocked(raw: E): boolean;
  /** The page follows the fingers: `travel` px of the stroke so far, positive towards the next tab. */
  follow(travel: number): void;
  /** Takes the step (1 next, -1 previous); resolves once the page has settled. */
  step(dir: -1 | 1): Promise<void>;
  /** The stroke ended short of a step: the page goes back where it was. */
  spring(): void;
  /** Resolves when the page is not animating (an entrance after a remount); a step waits for it. */
  whenIdle?(): Promise<void>;
}

/** One wheel event, as much of it as the tracker needs. */
export interface TrackerWheel<E = unknown> {
  t: number;
  deltaX: number;
  deltaY: number;
  /** `deltaMode`: 0 pixels, 1 lines. */
  deltaMode: number;
  /** `webkitDirectionInvertedFromDevice`; false flips `deltaX` back so fingers left still mean next. */
  natural?: boolean;
  shiftKey: boolean;
  altKey: boolean;
  ctrlKey: boolean;
  /** Where it landed, for choosing the target. */
  element: unknown;
  /** Handed back to `blocked`. */
  raw: E;
}

export interface StrokeTracker<E = unknown> {
  /** Adds a target; returns the removal. A remount registers the new instance before or after the old one leaves. */
  register(target: StrokeTarget<E>): () => void;
  /** A wheel event; true when the stroke is ours (the caller cancels its default). */
  wheel(e: TrackerWheel<E>): boolean;
  /** A native scroll phase message. */
  phase(m: PhaseMessage & { t: number }): void;
}

export interface TrackerOptions {
  quietMs?: number;
  setTimer?: (fn: () => void, ms: number) => unknown;
  clearTimer?: (id: unknown) => void;
}

export function createStrokeTracker<E = unknown>(opts: TrackerOptions = {}): StrokeTracker<E> {
  const quietMs = opts.quietMs ?? QUIET_MS;
  const setTimer = opts.setTimer ?? ((fn, ms) => setTimeout(fn, ms));
  const clearTimer = opts.clearTimer ?? ((id) => clearTimeout(id as ReturnType<typeof setTimeout>));

  const targets: StrokeTarget<E>[] = [];
  let stroke: StrokeState = initialStroke();
  let chosen: StrokeTarget<E> | null = null;
  /** `open` strokes move a page; `ignored` ones (blocked, nothing owns them) are left to the browser. */
  let status: 'open' | 'ignored' = 'ignored';
  let axis: 'x' | 'y' | null = null;
  let ax = 0;
  let ay = 0;
  /** A step is settling (or the page is still entering): a fresh stroke's commit waits. */
  let busy = false;
  /** The page is following the fingers and has not stepped. */
  let dragging = false;
  let queued: -1 | 0 | 1 = 0;
  let timer: unknown = null;
  /** A step is waiting for the page of this `id` to register after a remount. */
  let waiter: {
    id: string;
    resolve: (t: StrokeTarget<E> | null) => void;
    timer: unknown;
  } | null = null;

  /** The chosen target, or the instance that replaced it after a remount. */
  function live(): StrokeTarget<E> | null {
    if (chosen && targets.includes(chosen)) return chosen;
    const id = chosen?.id;
    if (id !== undefined) {
      const same = [...targets].reverse().find((t) => t.id === id);
      if (same) chosen = same;
      return same ?? null;
    }
    return null;
  }

  function pick(element: unknown): StrokeTarget<E> | null {
    let best: StrokeTarget<E> | null = null;
    let depth = -1;
    for (const t of targets) {
      const d = t.owns(element);
      if (d !== false && d >= depth) {
        best = t;
        depth = d;
      }
    }
    return best;
  }

  const allowOf = (t: StrokeTarget<E> | null) => {
    // Between two instances of a remounting page there is nobody to ask: the step is queued, and
    // the page that registers next is asked whether it can take it.
    if (!t) return { neg: busy, pos: busy };
    const n = t.neighbours();
    return { neg: n.prev, pos: n.next };
  };

  const stopQuiet = () => {
    if (timer !== null) clearTimer(timer);
    timer = null;
  };

  function armQuiet() {
    stopQuiet();
    timer = setTimer(() => {
      timer = null;
      if (busy || !dragging) return;
      dragging = false;
      live()?.spring();
    }, quietMs);
  }

  async function run(dir: -1 | 1): Promise<void> {
    busy = true;
    dragging = false;
    // The page this step is for, fixed now: a stroke that begins meanwhile cannot change it.
    const stepper = live();
    const id = stepper?.id;
    const current = () =>
      stepper && targets.includes(stepper)
        ? stepper
        : id === undefined
          ? null
          : ([...targets].reverse().find((t) => t.id === id) ?? null);
    try {
      await stepper?.step(dir);
      // The old page may be gone before the one that replaces it has registered: wait for it.
      await (await whenRegistered(current, id))?.whenIdle?.();
    } finally {
      busy = false;
    }
    const q = queued;
    queued = 0;
    if (q === 0) return;
    const t = current();
    const n = t?.neighbours();
    if (t && n && (q === 1 ? n.next : n.prev)) void run(q);
  }

  /**
   * The page of `id` (or the stepping page itself) once it is registered: now, or after a remount
   * when the new page registers; null if none does within `REMOUNT_MS` (one deadline timer, no polling).
   */
  function whenRegistered(
    current: () => StrokeTarget<E> | null,
    id: string | undefined,
  ): Promise<StrokeTarget<E> | null> {
    const first = current();
    if (first || id === undefined) return Promise.resolve(first);
    return new Promise((resolve) => {
      const timer = setTimer(() => {
        waiter = null;
        resolve(null);
      }, REMOUNT_MS);
      waiter = { id, resolve, timer };
    });
  }

  return {
    register(target) {
      targets.push(target);
      if (waiter && target.id === waiter.id) {
        const w = waiter;
        waiter = null;
        clearTimer(w.timer);
        w.resolve(target);
      }
      return () => {
        const i = targets.indexOf(target);
        if (i >= 0) targets.splice(i, 1);
      };
    },

    phase(m) {
      stroke = strokeReduce(stroke, { kind: 'phase', ...m }).state;
    },

    wheel(e) {
      if (e.ctrlKey || e.altKey) return false; // a pinch zoom; ⌥ is the Module switcher's
      const unit = e.deltaMode === 1 ? LINE_PX : 1;
      const along = (e.natural === false ? -e.deltaX : e.deltaX) * unit;
      const candidate = pick(e.element);
      const probe = live() ?? candidate;
      const input = (t: StrokeTarget<E> | null) =>
        ({ kind: 'wheel', t: e.t, delta: along, allow: allowOf(t) }) as const;
      let r = strokeReduce(stroke, input(probe));
      // A new stroke may belong to another surface: its neighbours decide whether it can step.
      if (r.fresh && !busy && candidate !== probe) r = strokeReduce(stroke, input(candidate));
      stroke = r.state;

      if (r.fresh) {
        // A new stroke while the last one still drags: it springs back first.
        if (dragging && !busy) live()?.spring();
        dragging = false;
        stopQuiet();
        axis = null;
        ax = 0;
        ay = 0;
        if (busy) {
          // A stroke that begins while a page settles belongs to that page, even when it has just
          // left and its replacement has not registered; it is judged when it commits.
          status = chosen ? 'open' : 'ignored';
        } else {
          chosen = candidate;
          status = !candidate || candidate.blocked(e.raw) ? 'ignored' : 'open';
        }
      }
      const t = live();
      if (status === 'ignored' || (!t && !busy)) return false;

      // What arrives while the page is moving, and the tail of a stroke that already stepped.
      if (busy) {
        if (e.shiftKey || Math.abs(e.deltaX) <= Math.abs(e.deltaY)) return false;
        if (r.commit !== 0 && queued === 0 && !t?.blocked(e.raw)) queued = r.commit;
        return true;
      }
      if (e.shiftKey || !t) return false;

      if (axis === null) {
        ax += Math.abs(e.deltaX);
        ay += Math.abs(e.deltaY);
        if (ax + ay < AXIS_PX) return ax >= ay;
        axis = ax >= ay ? 'x' : 'y';
      }
      if (axis !== 'x') return false;

      if (r.commit !== 0) {
        stopQuiet();
        t.follow(stroke.travel);
        void run(r.commit);
        return true;
      }
      if (stroke.committed) return true; // the rest of this stroke, momentum included
      dragging = true;
      t.follow(stroke.travel);
      armQuiet();
      return true;
    },
  };
}
