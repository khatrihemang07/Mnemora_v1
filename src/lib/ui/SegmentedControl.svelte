<!--
  SegmentedControl: single-choice toggle group, optionally with icons. Never deselects (clicking the lit segment keeps it lit).
  Segments are equal width and fill the row. Where the row is narrow (phone, under 360px) a
  group of more than three options becomes a 2-column grid instead of wrapping unevenly.
  Containment is applied only on the phone, where the control gets the full row width; on
  desktop it keeps its natural width. `twoRows` lays four or more options out as two rows of two at
  any width, for a control in a narrow popover where one row would overprint; a long label is cut
  with an ellipsis rather than spilling into the next segment, unless `wrap` is set: then the label
  runs onto a second line, so a name such as "Local AI Wrapper" reads in full.
  An option may carry a `count` (a small number after the label, red with `alert`), `attrs` (extra
  attributes on its button, e.g. a drag-target marker) and `lit` (a hue token: an inset ring in it, for a
  segment that is the current drop target). `value` may be null: no segment is lit.
  With `slide` the lit segment's pill is one element that glides to the new segment (transform and
  size over `--dur`, so instant under reduced motion) instead of each segment drawing its own; the
  first placement and a resize never animate.
-->
<script lang="ts" generics="T extends string">
  import { ToggleGroup } from 'bits-ui';
  import type { Component } from 'svelte';

  interface Option {
    value: T;
    label: string;
    icon?: Component<{ class?: string }>;
    /** Extra classes on the icon (e.g. to hide it where the bar is tight). */
    iconClass?: string;
    count?: number;
    alert?: boolean;
    attrs?: Record<string, string | undefined>;
    /** A Module hue token (`--hue-todo`): the segment wears an inset ring in it. */
    lit?: string | null;
  }
  interface Props {
    value: T | null;
    options: Option[];
    label: string;
    onchange: (value: T) => void;
    twoRows?: boolean;
    /** Lets a long label wrap onto more lines instead of being cut short. */
    wrap?: boolean;
    /** The lit pill glides between segments. */
    slide?: boolean;
  }
  let { value, options, label, onchange, twoRows = false, wrap = false, slide = false }: Props = $props();
  const gridWhenNarrow = $derived(options.length > 3);
  const twoByTwo = $derived(twoRows && gridWhenNarrow);

  let group = $state<HTMLElement | null>(null);
  /** Where the lit segment is inside the group; null with none lit. */
  let pill = $state<{ x: number; y: number; w: number; h: number } | null>(null);
  /** Set once the pill has its first place, so that placement is not animated. */
  let placed = $state(false);

  function place() {
    const on = group?.querySelector<HTMLElement>('[data-state="on"]');
    pill = on ? { x: on.offsetLeft, y: on.offsetTop, w: on.offsetWidth, h: on.offsetHeight } : null;
  }
  // One observer for the group's life: a resize re-places the pill without a glide.
  $effect(() => {
    if (!slide || !group) return;
    let first = true;
    const ro = new ResizeObserver(() => {
      // An observer reports once when it starts; that is not a resize.
      if (first) return void (first = false);
      placed = false;
      place();
      requestAnimationFrame(() => (placed = true));
    });
    ro.observe(group);
    const frame = requestAnimationFrame(() => (placed = true));
    return () => {
      cancelAnimationFrame(frame);
      ro.disconnect();
    };
  });
  // A new choice moves the pill (gliding once it has been placed).
  $effect(() => {
    if (!slide || !group) return;
    void value;
    void options;
    place();
  });
</script>

<div class="min-w-0 max-[719.98px]:@container">
  <ToggleGroup.Root
    type="single"
    bind:value={() => value ?? '', (v) => v && onchange(v as T)}
    aria-label={label}
    bind:ref={group}
    class="grid gap-0.5 rounded-sm bg-surface-2 p-0.5 {slide ? 'relative' : ''}
      {twoByTwo ? 'grid-cols-2' : 'auto-cols-fr grid-flow-col'}
      {gridWhenNarrow && !twoByTwo ? '@max-[360px]:grid-flow-row @max-[360px]:grid-cols-2' : ''}"
  >
    {#if slide && pill}
      <span
        aria-hidden="true"
        class="pointer-events-none absolute top-0 left-0 rounded-sm bg-surface shadow-card
          {placed ? 'transition-[transform,width,height] duration-(--dur) ease-out' : ''}"
        style:width="{pill.w}px"
        style:height="{pill.h}px"
        style:transform="translate3d({pill.x}px,{pill.y}px,0)"
      ></span>
    {/if}
    {#each options as o (o.value)}
      <ToggleGroup.Item
        value={o.value}
        {...o.attrs}
        style={o.lit ? `--lit-hue: var(${o.lit})` : undefined}
        class="{slide ? 'relative' : ''} inline-flex min-w-0 cursor-pointer items-center justify-center gap-1.5 rounded-sm px-2.5 text-sm font-medium text-muted select-none
          transition-[background-color,color,box-shadow] duration-(--dur) ease-out hover:text-ink
          data-[state=on]:text-ink {slide ? '' : 'data-[state=on]:bg-surface data-[state=on]:shadow-card'}
          {o.lit ? 'bg-hover shadow-[inset_0_0_0_1.5px_var(--lit-hue)]!' : ''}
          {wrap ? 'h-auto min-h-[max(1.75rem,calc(var(--row)-8px))] py-1 text-center text-balance' : 'h-[max(1.75rem,calc(var(--row)-8px))] whitespace-nowrap'}"
      >
        {#if o.icon}<o.icon class="size-3.5 {o.iconClass ?? ''}" />{/if}
        <span class={wrap ? 'min-w-0' : 'truncate'}>{o.label}</span>
        {#if o.count}
          <span class="text-xs tabular-nums {o.alert ? 'font-semibold text-danger' : 'font-normal text-faint'}">{o.count}</span>
        {/if}
      </ToggleGroup.Item>
    {/each}
  </ToggleGroup.Root>
</div>
