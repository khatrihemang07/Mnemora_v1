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

/** The neighbours to mount, the one in the direction of the last swipe first (-1 back, 1 on, 0 none yet). */
export function armOrder<T>(prev: T | undefined, next: T | undefined, lastStep: -1 | 0 | 1): T[] {
  const order = lastStep === -1 ? [prev, next] : [next, prev];
  return order.flatMap((e) => (e ? [e] : []));
}

/** Of the `mounted` pages, those that are `currentId` or its direct neighbours in `walk`. */
export function withinReach(
  walk: readonly string[],
  currentId: string,
  mounted: readonly string[],
): string[] {
  const at = walk.indexOf(currentId);
  if (at === -1) return [];
  return mounted.filter((id) => {
    const i = walk.indexOf(id);
    return i !== -1 && Math.abs(i - at) <= 1;
  });
}
