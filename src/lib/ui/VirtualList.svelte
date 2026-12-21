<!--
  VirtualList: a scrolling list that only renders the rows in view, so thousands of rows stay smooth.
  Wraps @tanstack/svelte-virtual. Rows may differ in height: each is measured once it renders, and
  `estimateSize` only guesses until then. `onnearend` fires while the last rows are in view, to load
  more; `onnearstart` while the first rows are (more above). `onviewport` reports scroll position.
  `columnClass` styles the inner column (e.g. a max width). Rows sit in translated boxes where `position: sticky` misplaces itself, so a pinned
  header is drawn as an overlay instead: rows where `isSticky` holds get `pinned` rendered at the
  top while they are being read, pushed up by the next one. When rows are added or removed above
  the ones being read, the scroll position follows the rows, so the view stays put. `scrollToIndex`,
  `scrollToOffset`, `reveal`, `offsetOf`, `indexAt` and `totalSize` let a parent jump to, and measure, rows.
-->
<script lang="ts" generics="T">
  import { rowIndexAt } from './row-at';
  import { createVirtualizer, type SvelteVirtualizer, type VirtualItem } from '@tanstack/svelte-virtual';
  import { get } from 'svelte/store';
  import type { Snippet } from 'svelte';
  import { untrack } from 'svelte';
  import { pinnedRow } from './pinned-row';
  import { keepSizes, keptSizes } from './row-sizes';
  import { nearestDelta } from './reveal';
  import { prefersReducedMotion } from './reduced-motion';
  import { type ScrollAnchor, anchoredScrollTop } from './scroll-anchor';

  interface Props {
    /** One entry per row. */
    items: T[];
    /** A stable key per row, so measured heights follow rows when items are added above. */
    getKey: (item: T, index: number) => string;
    /** A first guess of a row's height in px. */
    estimateSize: (item: T, index: number) => number;
    row: Snippet<[T, number]>;
    /** Called while one of the last `nearEnd` rows is rendered. May fire repeatedly; guard it. */
    onnearend?: () => void;
    nearEnd?: number;
    /** Like `onnearend`, for the first `nearStart` rows: load more above. New rows above never move the view. */
    onnearstart?: () => void;
    nearStart?: number;
    onviewport?: (scrollTop: number, height: number) => void;
    isSticky?: (item: T) => boolean;
    pinned?: Snippet<[T]>;
    class?: string;
    columnClass?: string;
    /** Marks the scroller `data-page-scroller` so the page's scroll position is remembered per Module (see PageView). */
    scrollKey?: string;
    /** Room in px kept after the last row, so it can scroll clear of something docked over the end (a fade, a box). */
    paddingEnd?: number;
  }
  let {
    items,
    getKey,
    estimateSize,
    row,
    onnearend,
    nearEnd = 3,
    onnearstart,
    nearStart = 3,
    onviewport,
    isSticky,
    pinned,
    class: cls = '',
    columnClass = '',
    scrollKey,
    paddingEnd = 0,
  }: Props = $props();

  let scroller = $state<HTMLDivElement | null>(null);
  let rows = $state.raw<VirtualItem[]>([]);
  let total = $state(0);
  let scrollTop = $state(0);
  let pinnedHeight = $state(0);
  let outerWidth = $state(0);
  // The scrollbar's width, so the overlay lines up with the rows under it. Size bindings only fire
  // when the border box changes, which a scrollbar appearing (the list growing past the view) does
  // not, so it is re-read whenever the list's height changes.
  let gutter = $state(0);
  $effect(() => {
    void total;
    void outerWidth;
    if (scroller) gutter = scroller.offsetWidth - scroller.clientWidth;
  });
  let instance: SvelteVirtualizer<HTMLDivElement, HTMLElement> | undefined;
  /** The first row in view and how far into it the view starts, to hold the view across inserts. */
  let anchor: ScrollAnchor | null = null;

  /** Rows measured on an earlier visit, so a remembered scroll position lands on the same rows. */
  const initialMeasurementsCache = keptSizes(untrack(() => scrollKey));

  const options = () => ({
    initialMeasurementsCache,
    count: items.length,
    getScrollElement: () => scroller,
    estimateSize: (i: number) => {
      const item = items[i];
      return item === undefined ? 0 : estimateSize(item, i);
    },
    getItemKey: (i: number) => {
      const item = items[i];
      return item === undefined ? i : getKey(item, i);
    },
    overscan: 4,
    paddingEnd,
  });

  const virtualizer = createVirtualizer<HTMLDivElement, HTMLElement>(untrack(options));

  // Leaving the page: keep what was measured for the next visit (see row-sizes.ts).
  $effect(() => () => untrack(() => keepSizes(scrollKey, instance?.takeSnapshot() ?? [])));

  // Mirror the store into state once mounted (the scroll element exists by then). Untracked: the
  // store's own callbacks read `items`, and re-subscribing on every change would restart it.
  $effect(() =>
    untrack(() =>
      virtualizer.subscribe((v) => {
        instance = v;
        rows = v.getVirtualItems();
        total = v.getTotalSize();
      }),
    ),
  );
  // Push new items/sizes in. `get` reads without subscribing, so this cannot loop.
  $effect(() => {
    void items;
    void estimateSize;
    void getKey;
    void paddingEnd;
    get(virtualizer).setOptions(options());
    untrack(holdAnchor);
  });

  $effect(() => {
    const last = rows.at(-1);
    if (last && last.index >= items.length - nearEnd) untrack(() => onnearend?.());
  });

  $effect(() => {
    const first = rows[0];
    if (first && first.index <= nearStart) untrack(() => onnearstart?.());
  });

  function measure(node: HTMLElement) {
    instance?.measureElement(node);
    return {
      destroy() {
        instance?.measureElement(null);
      },
    };
  }

  const pin = $derived.by(() => {
    if (!isSticky || !pinned) return null;
    const sticky = (i: number) => {
      const item = items[i];
      return item !== undefined && isSticky(item);
    };
    // The sticky rows around the view come from every row's measured (or estimated) start, not just
    // the rendered ones: a heading far above the view (a day with many rows) is no longer rendered.
    const cache = instance?.measurementsCache ?? [];
    const seen = rows.find((r) => r.start + r.size > scrollTop) ?? rows[0];
    if (!seen) return null;
    const near: { index: number; start: number }[] = [];
    for (let i = seen.index; i >= 0; i -= 1) {
      const m = cache[i];
      if (!m || !sticky(i)) continue;
      near.push({ index: i, start: m.start });
      if (m.start <= scrollTop) break;
    }
    for (let i = seen.index + 1; i < cache.length; i += 1) {
      const m = cache[i];
      if (!m || !sticky(i)) continue;
      near.push({ index: i, start: m.start });
      break;
    }
    return pinnedRow(near, scrollTop, () => true, pinnedHeight);
  });

  function reported() {
    if (!scroller) return;
    scrollTop = scroller.scrollTop;
    gutter = scroller.offsetWidth - scroller.clientWidth;
    const first = rows.find((r) => r.start + r.size > scrollTop);
    anchor = first ? { key: first.key, index: first.index, delta: scrollTop - first.start } : null;
    onviewport?.(scroller.scrollTop, scroller.clientHeight);
  }

  /**
   * Rows inserted or removed above the one being read move it; scroll by the same amount. Only an
   * index change counts: a row resizing is already followed by the virtualizer. Whatever the new
   * rows' real size turns out to be, the virtualizer corrects once they are measured.
   */
  function holdAnchor() {
    if (!scroller || !instance) return;
    const inst = instance;
    const keys = items.map((item, i) => getKey(item, i));
    const next = anchoredScrollTop(anchor, keys, (i) => inst.getOffsetForIndex(i, 'start')?.[0]);
    if (!next || !anchor) return;
    scroller.scrollTop = next.top;
    anchor.index = next.index;
  }

  /**
   * Forgets the row being held. Call before swapping in a different set of rows (not just adding
   * above), so a row that happens to exist in both is not kept in view over the jump that follows.
   */
  export function releaseAnchor() {
    anchor = null;
  }

  const reducedMotion = prefersReducedMotion;

  /**
   * Brings row `index` to the top. Rows jumped over keep their estimated heights, so the target's
   * start is exact however far the jump. Smooth (unless motion is reduced) for hops back.
   */
  export function scrollToIndex(index: number, smooth = false) {
    // An instant jump holds its row from now on: rows added above before the first scroll event
    // must not move it. (A smooth one is followed by the scroll events it causes.)
    const item = items[index];
    if (!smooth && item !== undefined) anchor = { key: getKey(item, index), index, delta: 0 };
    scroller?.scrollTo({ top: offsetOf(index), behavior: smooth && !reducedMotion() ? 'smooth' : 'auto' });
  }

  /**
   * Scrolls to `px` from the top of the list: instantly, or smoothly (unless motion is reduced).
   * An instant jump holds the row it lands in, like `scrollToIndex`, so the held row from before
   * the jump (still the scroll anchor until the next scroll event) cannot pull the view back and
   * rows added above before that event cannot move it. A smooth scroll leaves the anchor alone: the
   * scroll events it causes keep it current.
   */
  export function scrollToOffset(px: number, smooth = false) {
    if (!smooth) {
      const at = instance?.measurementsCache.find((m) => m.start + m.size > px);
      const item = at && items[at.index];
      anchor =
        at && item !== undefined ? { key: getKey(item, at.index), index: at.index, delta: px - at.start } : null;
    }
    scroller?.scrollTo({ top: px, behavior: smooth && !reducedMotion() ? 'smooth' : 'auto' });
  }

  /**
   * Scrolls just far enough to show row `index` in full, below the pinned heading (nothing when it
   * is in view). Where the row is not drawn yet this brings it into the drawn range; call again once
   * it is measured to be exact.
   */
  export function reveal(index: number) {
    const m = instance?.measurementsCache[index];
    if (!m || !scroller) return;
    const top = scroller.scrollTop;
    const delta = nearestDelta(
      { top: m.start, bottom: m.start + m.size },
      { top: top + pinnedHeight, bottom: top + scroller.clientHeight },
    );
    if (delta !== 0) scroller.scrollTop = top + delta;
  }

  /**
   * Where row `index` starts, in px from the top of the list. Its true start, not clamped to the
   * furthest the list can scroll (a short last row still reports where it is); scrolling there
   * clamps by itself.
   */
  export function offsetOf(index: number): number {
    return instance?.measurementsCache[index]?.start ?? 0;
  }

  /** The list's full height in px, the room kept after the last row (`paddingEnd`) included. */
  export function totalSize(): number {
    return total;
  }

  /** The view as it is now (not as of the last scroll event): its scroll offset and height in px. */
  export function viewport(): { top: number; height: number } {
    return { top: scroller?.scrollTop ?? 0, height: scroller?.clientHeight ?? 0 };
  }

  /** The row at `offset` px from the top of the list (the nearest rendered one when between). */
  export function indexAt(offset: number): number {
    return rowIndexAt(rows, offset);
  }
</script>

<div class="relative h-full">
  <div
    bind:this={scroller}
    bind:offsetWidth={outerWidth}
    data-page-scroller={scrollKey}
    class="overflow-y-auto [scrollbar-gutter:stable] {cls}"
    onscroll={reported}
  >
    <div class="relative {columnClass}" style="height: {total}px">
      {#each rows as r (r.key)}
        {@const item = items[r.index]}
        {#if item !== undefined}
          <div
            data-index={r.index}
            use:measure
            class="absolute top-0 left-0 w-full"
            style="transform: translateY({r.start}px)"
          >
            {@render row(item, r.index)}
          </div>
        {/if}
      {/each}
    </div>
  </div>
  {#if pin && pinned && items[pin.index] !== undefined}
    <div
      aria-hidden="true"
      class="pointer-events-none absolute top-0 left-0 z-[3] overflow-hidden {cls}"
      style="right: {gutter}px; height: auto"
    >
      <div
        class={columnClass}
        style="transform: translateY({pin.offset}px)"
        bind:clientHeight={pinnedHeight}
      >
        {@render pinned(items[pin.index] as T)}
      </div>
    </div>
  {/if}
</div>
