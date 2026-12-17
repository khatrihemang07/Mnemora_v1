/**
 * Pure maths of a phone segment bar with a lit pill that follows the finger, generic over the
 * segment count. Each bar keeps its own walk rules (what a settle on an index means) locally.
 */
import { PAGER_RUBBER, pagerRelease } from './swipe';

/** A segment's box inside the bar's track. */
export interface Box {
  left: number;
  width: number;
}

/** The pill may be pulled this far past the first or last segment. */
export const OVERSHOOT_PX = 24;

/**
 * What a released swipe on a segment bar (Todo's View bar, the Reflections kind bar) lands on, as an index into its segments.
 * The pill sat at `from` and was dragged `dx` (right is positive); `centers` are the segments'
 * centre x and `stepPx` one segment's width. It lands on the segment nearest the pill; a drag that
 * stays nearest to where it began still moves one on a flick or a third of a segment (the Module
 * pager's rule). Never past either end.
 */
export function settleIndex(a: {
  from: number;
  dx: number;
  velocity: number;
  centers: readonly number[];
  stepPx: number;
}): number {
  const last = a.centers.length - 1;
  const at = (a.centers[a.from] ?? 0) + a.dx;
  let nearest = 0;
  for (let i = 1; i <= last; i++) {
    if (Math.abs((a.centers[i] ?? 0) - at) < Math.abs((a.centers[nearest] ?? 0) - at)) nearest = i;
  }
  if (nearest !== a.from) return nearest;
  // The pager's step is -1 for a drag to the right.
  const step = pagerRelease({
    dx: a.dx,
    velocity: a.velocity,
    width: a.stepPx,
    hasPrev: true,
    hasNext: true,
  });
  return Math.max(0, Math.min(last, a.from - step));
}

/**
 * The pill's box: under segment `from` at rest, or where a finger has pulled it `pull` px (its width
 * follows the segments it passes). Past either end it rubber-bands and squishes against the track's
 * edge instead of sliding out of it. Null until the segments are measured.
 */
export function pillBox(boxes: readonly Box[], from: number, pull: number | null): Box | null {
  const here = boxes[from];
  if (!here) return null;
  if (pull === null) return here;
  const centers = boxes.map((b) => b.left + b.width / 2);
  const first = centers[0] ?? 0;
  const last = centers[centers.length - 1] ?? 0;
  const raw = (centers[from] ?? 0) + pull;
  // A pull that began on an end segment and goes outward is already scaled by the gesture; one that
  // travelled there from further in is scaled here.
  const scaled = (from === 0 && pull < 0) || (from === centers.length - 1 && pull > 0);
  const over = (d: number) => Math.min(OVERSHOOT_PX, scaled ? d : d * PAGER_RUBBER);
  const c = raw < first ? first - over(first - raw) : raw > last ? last + over(raw - last) : raw;
  const at = Math.max(first, Math.min(last, c));
  let i = 0;
  while (i < centers.length - 2 && at > (centers[i + 1] ?? 0)) i++;
  const a = boxes[i];
  const b = boxes[i + 1];
  if (!a || !b) return here;
  const span = (centers[i + 1] ?? 1) - (centers[i] ?? 0);
  const t = (at - (centers[i] ?? 0)) / span || 0;
  const width = a.width + (b.width - a.width) * t;
  const lo = boxes[0]?.left ?? 0;
  const tail = boxes[boxes.length - 1];
  const hi = (tail?.left ?? 0) + (tail?.width ?? 0);
  const left = Math.max(lo, c - width / 2);
  return { left, width: Math.min(hi, c + width / 2) - left };
}

/** Where arrow keys, Home and End move focus among `count` tabs (it never wraps); null for any other key. */
export function tabKeyTarget(index: number, key: string, count: number): number | null {
  if (key === 'ArrowRight') return Math.min(count - 1, index + 1);
  if (key === 'ArrowLeft') return Math.max(0, index - 1);
  if (key === 'Home') return 0;
  if (key === 'End') return count - 1;
  return null;
}
