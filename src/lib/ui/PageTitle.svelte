<!--
  PageTitle: a page's big title in the content, on desktop only (a phone's `PageHeader` draws its own), with the view's `icon` in the accent colour before it.
  `sub` is a muted line under it ("◎ 11 tasks") and `aside` sits at the right of the title row
  (progress, view options). While the title is in view, `out` is false; once half of it (or all of `sub`, where
  there is one) has scrolled out of the page's scroller `out` turns true and the big title fades away. Give it to `PageHeader` as `titleOut` so the top bar's small
  title fades in at that moment, and the title is never shown twice.
-->
<script lang="ts">
  import type { Component, Snippet } from 'svelte';
  import { viewport } from '../viewport.svelte';
  import { bigTitleOut, TITLE_HANDOVER } from './page-header.svelte';

  let {
    title,
    icon: Icon,
    out = $bindable(false),
    sub,
    aside,
    heading: custom,
  }: {
    title: string;
    /** The view's icon, drawn in the accent colour before the title. */
    icon?: Component<{ class?: string }>;
    out?: boolean;
    sub?: Snippet;
    aside?: Snippet;
    /** Replaces the icon and title with the page's own (a List's emoji and click-to-rename name). */
    heading?: Snippet;
  } = $props();

  let heading = $state<HTMLElement | null>(null);
  let below = $state<HTMLElement | null>(null);
  // The big title fades out as the top bar's fades in, and back; --dur is 0 under Reduce motion.
  const fade = $derived(`transition-opacity duration-(--dur) ease-out ${out ? 'opacity-0' : ''}`);

  $effect(() => {
    // The line under the title, where there is one, is the last to go, and only once all of it has
    // scrolled out: fading it any sooner leaves its room blank, which also holds whatever pins
    // under it (Upcoming's week strip) that far below its place.
    const line = below;
    const last = line ?? heading;
    if (!last) return;
    const watch = new IntersectionObserver(
      (entries) => {
        const entry = entries[entries.length - 1];
        if (entry) out = line ? !entry.isIntersecting : bigTitleOut(entry.intersectionRatio);
      },
      { threshold: [0, TITLE_HANDOVER] },
    );
    watch.observe(last);
    return () => {
      watch.disconnect();
      out = false;
    };
  });
</script>

{#if !viewport.isPhone}
  <div data-page-title class="mb-1 pt-1">
    <div class="flex items-center gap-3">
      <div bind:this={heading} class="flex min-w-0 flex-1 items-center gap-3 {fade}" inert={out}>
        {#if custom}
          {@render custom()}
        {:else}
          {#if Icon}<span class="shrink-0 text-accent"><Icon class="size-7" /></span>{/if}
          <h1
            class="min-w-0 flex-1 truncate font-content text-3xl leading-[1.2]"
            style="font-weight: var(--display-weight); letter-spacing: var(--display-track)"
          >
            {title}
          </h1>
        {/if}
      </div>
      {#if aside}<div class="flex shrink-0 items-center gap-3">{@render aside()}</div>{/if}
    </div>
    <!-- Faded out, it takes no press either: the top bar has what it held. -->
    {#if sub}<div bind:this={below} class="mt-0.5 text-sm text-muted {fade}" inert={out}>{@render sub()}</div>{/if}
  </div>
{/if}
