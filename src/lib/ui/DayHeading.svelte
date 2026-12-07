<!--
  DayHeading: the heading of a day on every screen that groups by day (Journal, Todo, Activity,
  Sync): the written date in the display font ("Friday, 4 December"), the year when it is not this
  year, a Today, Yesterday or Tomorrow badge and, at the right, an optional `summary` (a count, as text or a
  snippet) in faint small digits (it wraps under the title when the line is full; the title never wraps), then optional `actions` (Todo Today's view options). `summaryDesktopOnly` hides the summary on a phone. `flash` tints it once (the Journal's
  calendar jump). `sticky` pins it to the top of its scroller while its own day scrolls past (a
  plain page; a VirtualList pins through its own `pinned` overlay instead). It has its own
  background so rows never show through a pinned copy.
-->
<script lang="ts">
  import type { Snippet } from 'svelte';
  import { dayHeading, dayHue } from '../time/day-heading';

  interface Props {
    /** `YYYY-MM-DD`. */
    date: string;
    /** Today, `YYYY-MM-DD`, on the device's calendar. */
    today: string;
    summary?: string | Snippet;
    actions?: Snippet;
    summaryDesktopOnly?: boolean;
    flash?: boolean;
    sticky?: boolean;
    class?: string;
  }
  let {
    date,
    today,
    summary,
    actions,
    summaryDesktopOnly = false,
    flash = false,
    sticky = false,
    class: cls = '',
  }: Props = $props();
  const heading = $derived(dayHeading(date, today));
</script>

<header
  class="flex flex-wrap items-baseline gap-x-2.5 gap-y-0.5 bg-bg pt-3 pb-2 {sticky ? 'sticky top-0 z-10' : ''} {flash ? 'flash-header' : ''} {cls}"
  data-day-heading={date}
  data-view-swipe
>
  <h2
    class="font-content text-2xl leading-[1.15] whitespace-nowrap"
    style="font-weight: var(--display-weight); letter-spacing: var(--display-track)"
  >
    {heading.title}
  </h2>
  {#if heading.year}<span class="font-content text-lg leading-normal whitespace-nowrap text-faint">{heading.year}</span>{/if}
  {#if heading.badge}
    <span
      style="--badge-hue: var({dayHue(date, today)})"
      class="rounded-full whitespace-nowrap bg-[color-mix(in_oklch,var(--badge-hue)_24%,transparent)] px-2 py-px text-2xs font-semibold text-[color-mix(in_oklab,var(--badge-hue)_65%,var(--ink))]"
    >
      {heading.badge}
    </span>
  {/if}
  {#if summary || actions}
    <div data-no-view-swipe class="ml-auto flex items-center gap-3">
      {#if summary}
        <span class="shrink-0 whitespace-nowrap text-xs text-faint tabular-nums {summaryDesktopOnly ? 'hidden desktop:block' : ''}">
          {#if typeof summary === 'string'}{summary}{:else}{@render summary()}{/if}
        </span>
      {/if}
      {#if actions}{@render actions()}{/if}
    </div>
  {/if}
</header>
