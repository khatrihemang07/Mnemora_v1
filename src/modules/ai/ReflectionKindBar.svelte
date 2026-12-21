<!--
  ReflectionKindBar: the Day · Week · Month control of the Reflections page. On the desktop a
  `SegmentedControl` at the top of the page. On a phone the page puts it at the bottom, full width and
  just above the tab bar (Todo's View bar pattern): the lit pill sits under the current kind and a tap
  switches. A sideways swipe on the bar is a `data-no-pager` region (it never changes Module; the page
  above it still does) that the page makes a fluid pager (`swipeSurface`): the document follows the
  finger, and this bar only shows it: the pill travels to the neighbouring kind in step with the
  page (`progress`, `pillPullFor` in lib/segment-bar.ts) and settles with it, rubber-banding past
  Day and Month. The pill is instant under reduced motion; it still follows the finger. Arrow keys,
  Home and End move focus between the kinds (roving tabindex). The page hides the bar while the
  keyboard is up.
-->
<script lang="ts">
  import { untrack } from 'svelte';
  import type { ReflectionKind } from '../../lib/ipc/bindings';
  import type { SwipeProgress } from '../../lib/swipe-surface';
  import SegmentedControl from '../../lib/ui/SegmentedControl.svelte';
  import { viewport } from '../../lib/viewport.svelte';
  import { type Box, pillBox, pillPullFor, tabKeyTarget } from '../../lib/segment-bar';
  import { KIND_LABEL, KIND_ORDER } from './reflection-period';

  interface Props {
    kind: ReflectionKind;
    onchange: (kind: ReflectionKind) => void;
    /** Where the page is while a swipe drags or settles it; null at rest. */
    progress?: SwipeProgress | null;
  }
  let { kind, onchange, progress = null }: Props = $props();

  let track = $state<HTMLDivElement | null>(null);
  /** Each segment's box inside the track, measured. */
  let boxes = $state<Box[]>([]);

  const from = $derived(KIND_ORDER.indexOf(kind));
  const centers = $derived(boxes.map((b) => b.left + b.width / 2));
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
  <div data-no-pager class="h-14 shrink-0 border-t border-line bg-side px-2 py-0.5">
    <div
      bind:this={track}
      role="tablist"
      aria-label="Reflection kind"
      tabindex="-1"
      class="relative grid h-full touch-pan-y grid-cols-3 gap-0.5 rounded-lg bg-surface-2 p-0.5"
      {onkeydown}
    >
      {#if pill}
        <span
          aria-hidden="true"
          class="pointer-events-none absolute inset-y-0.5 left-0 rounded-md bg-[color-mix(in_srgb,var(--hue-ai)_16%,var(--surface-2))]
            {progress === null ? 'transition-[transform,width] duration-(--dur) ease-out motion-reduce:transition-none' : ''}"
          style:transition={progress?.settling ? settling : undefined}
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
