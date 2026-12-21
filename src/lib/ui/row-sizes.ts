import type { VirtualItem } from '@tanstack/svelte-virtual';

/**
 * The measured row sizes of each remembered list (its `scrollKey`), for this session. A page is
 * drawn afresh each time it is shown, and a VirtualList that starts again from estimates puts the
 * remembered scroll position (pixels) on different rows: the Journal drifted on every return. Seeded
 * with these sizes, the same pixels are the same rows again. Sizes follow rows by key, so rows
 * added or removed since are fine.
 */
const kept = new Map<string, VirtualItem[]>();

/** The sizes kept for `scrollKey`: a copy, as the virtualizer takes the array it is given. */
export const keptSizes = (scrollKey: string | undefined): VirtualItem[] =>
  scrollKey === undefined ? [] : [...(kept.get(scrollKey) ?? [])];

/** Keeps a list's measured sizes (the virtualizer's `takeSnapshot()`) when it goes away. */
export function keepSizes(scrollKey: string | undefined, sizes: VirtualItem[]): void {
  if (scrollKey !== undefined && sizes.length > 0) kept.set(scrollKey, sizes);
}
