<!--
  ViewBar (phone): Todo's row of views at the bottom of the page, full width and just above the tab
  bar: Inbox · Today · Upcoming and ☰, which opens the Lists sheet (All, Done and every List). The lit
  pill sits under the segment of the current view; on All, Done or a List it is under ☰. A tap
  switches view. A sideways swipe on the bar, and only there (`TodoPage` attaches the swipe surface,
  `lib/swipe-surface.ts`, to this bar: a drag on the list is the Module pager's), walks the views
  like the Module pager walks Modules: finger left is the next view, the list slides with the finger,
  and this bar only shows it: the pill travels to the neighbouring segment in step with the page
  (`progress`, `pillPullFor` in lib/segment-bar.ts) and settles with it. A fifth of the width or a
  flick commits, one view per swipe; past Upcoming it opens the Lists sheet; before Inbox and after
  ☰ it rubber-bands. The click that ends a swipe is swallowed by the surface. Touch sized: each segment a full-height target. Arrow keys, Home and End move focus (roving tabindex). The page
  hides the bar while the keyboard is up or Todo search is open.
-->
<script lang="ts">
  import { untrack } from 'svelte';
  import Menu from '~icons/lucide/menu';
  import { pillBox, pillPullFor, tabKeyTarget } from '../../lib/segment-bar';
  import type { SwipeProgress } from '../../lib/swipe-surface';
  import { todoNav } from './nav.svelte';
  import { VIEW_ICONS } from './view-icons';
  import { PHONE_STOPS } from './view-walk';
  import { activeSegment, PHONE_SEGMENTS, smartView, viewLabel } from './views';

  let {
    onmore,
    moreOpen,
    progress = null,
  }: {
    onmore: () => void;
    moreOpen: boolean;
    /** Where the page is while a swipe drags or settles it; null at rest. */
    progress?: SwipeProgress | null;
  } = $props();

  const active = $derived(activeSegment(todoNav.view));

  let track = $state<HTMLDivElement | null>(null);
  /** Each stop's box inside the track, measured. */
  let boxes = $state<{ left: number; width: number }[]>([]);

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

  /** The pill's box: under the lit segment, or travelling with the page while a swipe moves it. */
  // The segment the pill left from, held while the page moves: the step changes the current view or
  // kind before the swipe ends, and the pill must not count that step twice.
  let leftFrom = $state<number | null>(null);
  $effect.pre(() => {
    const moving = progress !== null;
    untrack(() => (leftFrom = moving ? (leftFrom ?? from) : null));
  });
  const pillFrom = $derived(leftFrom ?? from);
  const pill = $derived(
    pillBox(
      boxes,
      pillFrom,
      progress ? pillPullFor(centers, pillFrom, progress.offset, progress.size) : null,
    ),
  );
  /** The settle after a release takes the page's two `--dur`; a drag has no transition at all. */
  const settling = 'transform calc(var(--dur) * 2) var(--ease), width calc(var(--dur) * 2) var(--ease)';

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

<div class="h-14 shrink-0 border-t border-line bg-side px-2 py-1">
  <div
    bind:this={track}
    role="tablist"
    aria-label="Todo views"
    tabindex="-1"
    class="relative grid h-full touch-pan-y grid-cols-[1fr_1fr_1fr_3.5rem] gap-0.5 rounded-lg bg-surface-2 p-[3px]"
    {onkeydown}
  >
    {#if pill}
      <span
        aria-hidden="true"
        class="pointer-events-none absolute inset-y-[3px] left-0 rounded-md bg-[color-mix(in_srgb,var(--hue-todo)_16%,var(--surface-2))]
          {progress === null ? 'transition-[transform,width] duration-(--dur) ease-out' : ''}"
        style:transition={progress?.settling ? settling : undefined}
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
