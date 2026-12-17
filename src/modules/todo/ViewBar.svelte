<!--
  ViewBar (phone): Todo's row of views at the bottom of the page, full width and just above the tab
  bar: Inbox · Today · Upcoming and ☰, which opens the Lists sheet (All, Done and every List). The lit
  pill sits under the segment of the current view; on All, Done or a List it is under ☰. A tap
  switches view. A swipe on the bar walks the views too (`data-no-pager`, so it never changes
  Module; the page above it still does): the pill follows the finger, and on release settles on the
  nearest segment (a flick moves one) and the view changes with a light tick. Past Upcoming it opens
  the Lists sheet; before Inbox it rubber-bands; from ☰ a swipe towards Upcoming goes there (the
  walk is `phoneSettle` in view-walk.ts, the drag maths is the Module pager's in lib/swipe.ts). The
  click that ends a swipe is swallowed. Touch sized: each segment a full-height target. Arrow keys, Home and End move focus (roving tabindex). The page
  hides the bar while the keyboard is up or Todo search is open.
-->
<script lang="ts">
  import { untrack } from 'svelte';
  import Menu from '~icons/lucide/menu';
  import { lightTick } from '../../lib/haptic';
  import { createPagerGesture, PAGER_RUBBER, type PagerGesture, type PagerSample, releaseVelocity } from '../../lib/swipe';
  import { viewport } from '../../lib/viewport.svelte';
  import { todoNav } from './nav.svelte';
  import { VIEW_ICONS } from './view-icons';
  import { PHONE_STOPS, type PhoneStop, phoneSettle, tabKeyTarget } from './view-walk';
  import { activeSegment, PHONE_SEGMENTS, smartView, viewLabel } from './views';

  let { onmore, moreOpen }: { onmore: () => void; moreOpen: boolean } = $props();

  /** The pill may be pulled this far past the first or last segment. */
  const OVERSHOOT_PX = 24;
  /** A click this soon after a swipe is its tail and must not press a segment. */
  const CLICK_GUARD_MS = 350;

  const active = $derived(activeSegment(todoNav.view));

  let bar = $state<HTMLDivElement | null>(null);
  let track = $state<HTMLDivElement | null>(null);
  /** Each stop's box inside the track, measured. */
  let boxes = $state<{ left: number; width: number }[]>([]);
  /** How far the finger has pulled the pill; null while it rests. */
  let pull = $state<number | null>(null);

  function measure() {
    if (!track) return;
    boxes = [...track.querySelectorAll<HTMLElement>('[role="tab"]')].map((el) => ({
      left: el.offsetLeft,
      width: el.offsetWidth,
    }));
  }
  $effect(() => {
    if (!track) return;
    measure();
    const ro = new ResizeObserver(measure);
    ro.observe(track);
    return () => ro.disconnect();
  });

  const centers = $derived(boxes.map((b) => b.left + b.width / 2));
  const from = $derived(PHONE_STOPS.indexOf(active));

  /** The pill's box: under the lit segment, or where the finger has pulled it (its width follows the segments it passes). */
  const pill = $derived.by(() => {
    const here = boxes[from];
    if (!here) return null;
    if (pull === null) return here;
    const first = centers[0] ?? 0;
    const last = centers[centers.length - 1] ?? 0;
    const raw = (centers[from] ?? 0) + pull;
    // Past an end the pill rubber-bands: a pull that began on that end stop is already scaled by
    // the gesture; one that travelled there from further in is scaled here.
    const scaled = (from === 0 && pull < 0) || (from === centers.length - 1 && pull > 0);
    const over = (d: number) => Math.min(OVERSHOOT_PX, scaled ? d : d * PAGER_RUBBER);
    const c = raw < first ? first - over(first - raw) : raw > last ? last + over(raw - last) : raw;
    const at = Math.max(first, Math.min(last, c));
    let i = 0;
    while (i < centers.length - 2 && at > (centers[i + 1] ?? 0)) i++;
    const a = boxes[i];
    const b = boxes[i + 1];
    if (!a || !b) return here;
    const t = ((at - (centers[i] ?? 0)) / ((centers[i + 1] ?? 1) - (centers[i] ?? 0))) || 0;
    const width = a.width + (b.width - a.width) * t;
    // Past an end the pill squishes against the track's edge instead of sliding out of it.
    const lo = boxes[0]?.left ?? 0;
    const hi = (boxes[boxes.length - 1]?.left ?? 0) + (boxes[boxes.length - 1]?.width ?? 0);
    const left = Math.max(lo, c - width / 2);
    return { left, width: Math.min(hi, c + width / 2) - left };
  });

  // --- the swipe ---
  let gesture: PagerGesture | null = null;
  let pointer = -1;
  let samples: PagerSample[] = [];
  let startX = 0;
  let clickGuardUntil = 0;

  function onpointerdown(e: PointerEvent) {
    if (e.pointerType !== 'touch' || !viewport.isPhone || !bar || !e.isPrimary) return;
    const start = untrack(() => from);
    gesture = createPagerGesture({
      // The edge band (Android's Back gesture) is the screen's, not the bar's.
      width: window.innerWidth,
      // Dragged right moves the pill to a later stop; left, to an earlier one.
      hasPrev: start < PHONE_STOPS.length - 1,
      hasNext: start > 0,
    });
    pointer = e.pointerId;
    startX = e.clientX;
    samples = [];
    gesture.down(e.clientX, e.clientY, e.timeStamp);
  }

  function onpointermove(e: PointerEvent) {
    if (!gesture || e.pointerId !== pointer) return;
    const r = gesture.move(e.clientX, e.clientY, e.timeStamp);
    if (r.phase === 'vertical') return abort();
    if (r.phase !== 'locked') return;
    samples.push({ x: e.clientX, t: e.timeStamp });
    pull = r.offset;
  }

  function onpointerup(e: PointerEvent) {
    if (!gesture || e.pointerId !== pointer) return;
    const locked = pull !== null;
    samples.push({ x: e.clientX, t: e.timeStamp });
    const target = locked
      ? phoneSettle({
          from: PHONE_STOPS[from] as PhoneStop,
          dx: e.clientX - startX,
          velocity: releaseVelocity(samples),
          centers,
          stepPx: boxes[0]?.width ?? 1,
        })
      : null;
    abort();
    if (!locked) return;
    clickGuardUntil = performance.now() + CLICK_GUARD_MS;
    if (target === null) return;
    lightTick();
    if (target === 'lists') onmore();
    else todoNav.go(smartView(target));
  }

  /** The system took the touch: the pill settles back where it was. */
  function onpointercancel(e: PointerEvent) {
    if (e.pointerId !== pointer) return;
    const locked = pull !== null;
    abort();
    if (locked) clickGuardUntil = performance.now() + CLICK_GUARD_MS;
  }

  function abort() {
    gesture?.cancel();
    gesture = null;
    pointer = -1;
    pull = null;
  }

  function onclickcapture(e: MouseEvent) {
    if (performance.now() >= clickGuardUntil) return;
    e.preventDefault();
    e.stopPropagation();
  }

  /** Arrow keys, Home and End move focus between the tabs, as the desktop's segments do; Enter or Space presses. */
  function onkeydown(e: KeyboardEvent) {
    const tabs = [...(track?.querySelectorAll<HTMLElement>('[role="tab"]') ?? [])];
    const at = tabs.indexOf(e.target as HTMLElement);
    const to = at < 0 ? null : tabKeyTarget(at, e.key, tabs.length);
    if (to === null) return;
    e.preventDefault();
    tabs[to]?.focus();
  }

  const seg =
    'relative z-10 grid h-full cursor-pointer place-items-center rounded-md text-sm font-medium transition-colors duration-(--dur) ease-out active:scale-[0.98]';
</script>

<div bind:this={bar} data-no-pager class="h-14 shrink-0 border-t border-line bg-side px-2 py-1">
  <div
    bind:this={track}
    role="tablist"
    aria-label="Todo views"
    tabindex="-1"
    class="relative grid h-full touch-pan-y grid-cols-[1fr_1fr_1fr_3.5rem] gap-0.5 rounded-lg bg-surface-2 p-[3px]"
    {onpointerdown}
    {onpointermove}
    {onpointerup}
    {onpointercancel}
    {onclickcapture}
    {onkeydown}
  >
    {#if pill}
      <span
        aria-hidden="true"
        class="pointer-events-none absolute inset-y-[3px] left-0 rounded-md bg-[color-mix(in_srgb,var(--hue-todo)_16%,var(--surface-2))]
          {pull === null ? 'transition-[transform,width] duration-(--dur) ease-out' : ''}"
        style:width="{pill.width}px"
        style:transform="translate3d({pill.left}px,0,0)"
      ></span>
    {/if}
    {#each PHONE_SEGMENTS as id (id)}
      {@const Icon = VIEW_ICONS[id]}
      <button
        type="button"
        role="tab"
        aria-selected={active === id}
        tabindex={active === id ? 0 : -1}
        onclick={() => todoNav.go(smartView(id))}
        class="{seg} {active === id ? 'font-semibold text-ink' : 'text-muted'}"
      >
        <span class="flex items-center gap-1.5"><Icon class="size-4" />{viewLabel(id)}</span>
      </button>
    {/each}
    <button
      type="button"
      role="tab"
      aria-selected={active === 'more'}
      tabindex={active === 'more' ? 0 : -1}
      aria-haspopup="dialog"
      aria-expanded={moreOpen}
      aria-label="All, Done and Lists"
      onclick={onmore}
      class="{seg} {active === 'more' ? 'font-semibold text-ink' : 'text-muted'}"
    >
      <Menu class="size-5" />
    </button>
  </div>
</div>
