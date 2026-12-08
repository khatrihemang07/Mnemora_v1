/**
 * Pure rules of the phone pager's page track: the order its pages sit in the DOM, which neighbour
 * is mounted first, and which mounted pages stay.
 */

/**
 * Pages in walk order (left to right), whoever is current. Moving a mounted page's element in the
 * DOM (what a keyed each does when the order changes) resets its scroll position, so the order of
 * the track must never depend on which page is current.
 */
export function byWalkOrder<T extends { side: number }>(slots: readonly T[]): T[] {
  return [...slots].sort((a, b) => a.side - b.side);
}

/** How many Modules each side of the current one stay mounted. */
export const REACH = 2;

/**
 * The Modules within REACH of `currentId` in `walk`, in the order to mount them: nearest first, and
 * within a distance the one in the direction of the last swipe (-1 back, 1 on, 0 none yet) first.
 */
export function armOrder(
  walk: readonly string[],
  currentId: string,
  lastStep: -1 | 0 | 1,
): string[] {
  const at = walk.indexOf(currentId);
  if (at === -1) return [];
  const dirs = lastStep === -1 ? [-1, 1] : [1, -1];
  const out: string[] = [];
  for (let d = 1; d <= REACH; d++) {
    for (const dir of dirs) {
      const id = walk[at + dir * d];
      if (id !== undefined) out.push(id);
    }
  }
  return out;
}

/** Of the `mounted` pages, those that are `currentId` or within REACH of it in `walk`. */
export function withinReach(
  walk: readonly string[],
  currentId: string,
  mounted: readonly string[],
): string[] {
  const at = walk.indexOf(currentId);
  if (at === -1) return [];
  return mounted.filter((id) => {
    const i = walk.indexOf(id);
    return i !== -1 && Math.abs(i - at) <= REACH;
  });
}

/**
 * The one page to mount while a commit settles: of the two pages beyond the page being slid to, in the
 * direction of travel, the nearer one that is not `mounted` yet (the one a distance away only if the
 * window fell behind), else undefined. `currentId` is the page being left.
 */
export function settleMount(
  walk: readonly string[],
  currentId: string,
  step: -1 | 1,
  mounted: readonly string[],
): string | undefined {
  const at = walk.indexOf(currentId);
  if (at === -1) return undefined;
  for (let d = 2; d <= REACH + 1; d++) {
    const id = walk[at + step * d];
    if (id !== undefined && !mounted.includes(id)) return id;
  }
  return undefined;
}

/**
 * Whether the page `refill` (from `settleMount`) is mounted right after the promote. Only when no settle
 * ran at all (Reduce motion, or the slide was skipped): a settle that a touch caught leaves the refill
 * to the idle arming, which waits out the touch, so nothing mounts under the next drag.
 */
export function refillAfterPromote(opts: {
  refill: string | undefined;
  armed: readonly string[];
  hadSettle: boolean;
  caught: boolean;
}): boolean {
  const { refill, armed, hadSettle, caught } = opts;
  return refill !== undefined && !armed.includes(refill) && !hadSettle && !caught;
}
