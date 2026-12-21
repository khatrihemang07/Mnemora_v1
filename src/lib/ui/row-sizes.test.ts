import { Virtualizer } from '@tanstack/svelte-virtual';
import { describe, expect, it } from 'vitest';
import { keepSizes, keptSizes } from './row-sizes';

/** A virtualizer over `keys` with no scroll element: offsets come from sizes alone. */
const list = (keys: string[], seed: ReturnType<typeof keptSizes> = []) =>
  new Virtualizer<HTMLDivElement, HTMLElement>({
    count: keys.length,
    getScrollElement: () => null,
    estimateSize: () => 100,
    getItemKey: (i) => keys[i] ?? i,
    scrollToFn: () => {},
    observeElementRect: () => {},
    observeElementOffset: () => {},
    initialMeasurementsCache: seed,
  });

/** Where row `i` starts in `v`'s layout. */
const startOf = (v: ReturnType<typeof list>, i: number) => {
  v.getTotalSize(); // lays the rows out
  return v.measurementsCache[i]?.start;
};

describe('row sizes across visits', () => {
  it('a list seeded with the kept sizes puts each row where it was, so a saved scroll position lands on the same row', () => {
    const keys = ['a', 'b', 'c', 'd'];
    const first = list(keys);
    first.getTotalSize(); // laid out from estimates, as on screen before rows measure
    first.resizeItem(0, 340);
    first.resizeItem(1, 20);
    first.resizeItem(2, 610);
    const where = startOf(first, 3);
    expect(where).toBe(970);

    keepSizes('journal-test', first.takeSnapshot());
    expect(startOf(list(keys), 3)).toBe(300); // estimates: the drift
    expect(startOf(list(keys, keptSizes('journal-test')), 3)).toBe(where);
  });

  it('sizes follow rows by key when rows were added above since', () => {
    const first = list(['b', 'c']);
    first.getTotalSize();
    first.resizeItem(0, 250);
    keepSizes('shifted', first.takeSnapshot());
    const again = list(['a', 'b', 'c'], keptSizes('shifted'));
    expect(startOf(again, 2)).toBe(100 + 250);
  });

  it('keeps nothing without a scroll key or measurements', () => {
    keepSizes(undefined, [{ index: 0, key: 'a', start: 0, size: 5, end: 5, lane: 0 }]);
    keepSizes('empty', []);
    expect(keptSizes(undefined)).toEqual([]);
    expect(keptSizes('empty')).toEqual([]);
  });
});
