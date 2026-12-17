<!--
  ReflectionKindBar: the Day · Week · Month control of the Reflections page. On the desktop a
  `SegmentedControl` at the top of the page. On a phone the page puts it at the bottom, full width and
  just above the tab bar (Todo's View bar pattern): the lit pill sits under the current kind, a tap
  switches, and a swipe on the bar is a `data-no-pager` region (it never changes Module; the page
  above it still does): the pill follows the finger, and on release settles on the nearest kind (a
  flick moves one), the kind changes with a light tick, and it rubber-bands past Day and Month (the
  walk is `kindSettle` in kind-walk.ts, the drag maths is the Module pager's in lib/swipe.ts). The
  click that ends a swipe is swallowed. The pill and its settle are instant under reduced motion; it
  still follows the finger. Arrow keys, Home and End move focus between the kinds (roving tabindex).
  The page hides the bar while the keyboard is up.
-->
<script lang="ts">
  import { untrack } from 'svelte';
  import type { ReflectionKind } from '../../lib/ipc/bindings';
  import { lightTick } from '../../lib/haptic';
  import {
    createPagerGesture,
    type PagerGesture,
    type PagerSample,
    releaseVelocity,
  } from '../../lib/swipe';
  import SegmentedControl from '../../lib/ui/SegmentedControl.svelte';
  import { viewport } from '../../lib/viewport.svelte';
  import { kindSettle, pillBox, tabKeyTarget, type Box } from './kind-walk';
  import { KIND_LABEL, KIND_ORDER } from './reflection-period';

  interface Props {
    kind: ReflectionKind;
    onchange: (kind: ReflectionKind) => void;
  }
  let { kind, onchange }: Props = $props();

  /** A click this soon after a swipe is its tail and must not press a segment. */
  const CLICK_GUARD_MS = 350;

  let track = $state<HTMLDivElement | null>(null);
  /** Each segment's box inside the track, measured. */
  let boxes = $state<Box[]>([]);
  /** How far the finger has pulled the pill; null while it rests. */
  let pull = $state<number | null>(null);
  /** Where a released swipe is taking the pill until the page reports the new kind. */
  let landing = $state<number | null>(null);
  let landingTimer: ReturnType<typeof setTimeout> | undefined;

  const current = $derived(KIND_ORDER.indexOf(kind));
  const from = $derived(landing ?? current);
  const centers = $derived(boxes.map((b) => b.left + b.width / 2));
  const pill = $derived(pillBox(boxes, from, pull));

  // The page has the new kind: the pill's own position is the truth again.
  $effect(() => {
    void kind;
    untrack(() => {
      landing = null;
      clearTimeout(landingTimer);
    });
  });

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

  // --- the swipe ---
  let gesture: PagerGesture | null = null;
  let pointer = -1;
  let samples: PagerSample[] = [];
  let startX = 0;
  let clickGuardUntil = 0;

  function onpointerdown(e: PointerEvent) {
    if (e.pointerType !== 'touch' || !viewport.isPhone || !track || !e.isPrimary) return;
    const start = untrack(() => from);
    gesture = createPagerGesture({
      // The edge band (Android's Back gesture) is the screen's, not the bar's.
      width: window.innerWidth,
      // Dragged right moves the pill to a later kind; left, to an earlier one.
      hasPrev: start < KIND_ORDER.length - 1,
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
      ? kindSettle({
          from,
          dx: e.clientX - startX,
          velocity: releaseVelocity(samples),
          centers,
          stepPx: boxes[0]?.width ?? 1,
        })
      : from;
    abort();
    if (!locked) return;
    clickGuardUntil = performance.now() + CLICK_GUARD_MS;
    const to = KIND_ORDER[target];
    if (target === from || to === undefined) return;
    lightTick();
    landing = target;
    clearTimeout(landingTimer);
    landingTimer = setTimeout(() => (landing = null), 400);
    onchange(to);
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

  /** Arrow keys, Home and End move focus between the kinds; Enter or Space presses. */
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

{#if viewport.isPhone}
  <div data-no-pager class="h-14 shrink-0 border-t border-line bg-side px-2 py-1">
    <div
      bind:this={track}
      role="tablist"
      aria-label="Reflection kind"
      tabindex="-1"
      class="relative grid h-full touch-pan-y grid-cols-3 gap-0.5 rounded-lg bg-surface-2 p-[3px]"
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
          class="pointer-events-none absolute inset-y-[3px] left-0 rounded-md bg-[color-mix(in_srgb,var(--hue-ai)_16%,var(--surface-2))]
            {pull === null ? 'transition-[transform,width] duration-(--dur) ease-out motion-reduce:transition-none' : ''}"
          style:width="{pill.width}px"
          style:transform="translate3d({pill.left}px,0,0)"
        ></span>
      {/if}
      {#each KIND_ORDER as value (value)}
        <button
          type="button"
          role="tab"
          aria-selected={kind === value}
          tabindex={kind === value ? 0 : -1}
          onclick={() => onchange(value)}
          class="{seg} {kind === value ? 'font-semibold text-ink' : 'text-muted'}"
        >
          {KIND_LABEL[value]}
        </button>
      {/each}
    </div>
  </div>
{:else}
  <div data-no-pager class="w-full desktop:w-72">
    <SegmentedControl
      value={kind}
      label="Reflection kind"
      options={KIND_ORDER.map((value) => ({ value, label: KIND_LABEL[value] }))}
      {onchange}
    />
  </div>
{/if}
