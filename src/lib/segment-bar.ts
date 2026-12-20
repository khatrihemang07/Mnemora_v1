/**
 * Pure maths of a phone segment bar whose lit pill travels with the page content, generic over the
 * segment count. Each bar keeps its own walk rules (what a step from a segment means) locally.
 */
import { PAGER_RUBBER } from './swipe';

/** A segment's box inside the bar's track. */
export interface Box {
  left: number;
  width: number;
}

/** The pill may be pulled this far past the first or last segment. */
export const OVERSHOOT_PX = 24;

/**
 * How far the lit pill is pulled (px, signed) while the page content is `offset` px from rest of a
 * page `size` px wide: the pill travels from segment `from` to its neighbour in step with the
 * content, so the bar and the page move as one. Content going left (negative) heads for the next
 * segment, going right for the previous one; past either end the pill carries on by one segment's
 * width per page (the content has already rubber-banded).
 */
export function pillPullFor(
  centers: readonly number[],
  from: number,
  offset: number,
  size: number,
): number {
  if (offset === 0 || size <= 0) return 0;
  const t = Math.abs(offset) / size;
  const dir = offset < 0 ? 1 : -1;
  const here = centers[from];
  const there = centers[from + dir];
  if (here !== undefined && there !== undefined) return t * (there - here);
  const step = (centers[1] ?? 1) - (centers[0] ?? 0);
  return dir * t * step;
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
