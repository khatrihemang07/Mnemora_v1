import { listen } from '@tauri-apps/api/event';
import { inTauriWindow, isMac } from './platform';

/** One native scroll phase message: `phase` is the fingers' (`began`, `changed`, `ended`...), `momentum` the tail's, `none` when not in it. */
export interface ScrollPhase {
  /** When it arrived here (`performance.now()`, the clock of a wheel event's `timeStamp`). */
  t: number;
  phase: string;
  momentum: string;
}

type Listener = (m: ScrollPhase) => void;

const listeners = new Set<Listener>();
let started = false;

function start() {
  if (started || !isMac || !inTauriWindow()) return;
  started = true;
  void listen<{ phase: string; momentum: string }>('scroll-phase', (e) => {
    const m = { t: performance.now(), phase: e.payload.phase, momentum: e.payload.momentum };
    for (const l of listeners) l(m);
  });
}

/**
 * Listens to the trackpad's real scroll phases, which the Mac app forwards (`src-tauri/src/scroll_phases.rs`).
 * In the browser and on other systems nothing ever arrives: the stroke reducer then reads the
 * boundaries from the deltas (`stroke.ts`). Returns the unsubscribe.
 */
export function onScrollPhase(listener: Listener): () => void {
  start();
  listeners.add(listener);
  return () => listeners.delete(listener);
}
