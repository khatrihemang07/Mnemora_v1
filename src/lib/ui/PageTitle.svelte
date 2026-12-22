<!--
  PageTitle: a page's big title in the content, on desktop only (a phone's `PageHeader` draws its own), with the view's `icon` in the accent colour before it.
  `sub` is a muted line under it ("◎ 11 tasks") and `aside` sits at the right of the title row
  (progress, view options). While the title is in view, `out` is false; once it has scrolled out of
  the page's scroller `out` turns true. Give it to `PageHeader` as `titleOut` so the top bar's small
  title fades in at that moment, and the title is never shown twice.
-->
<script lang="ts">
  import type { Component, Snippet } from 'svelte';
  import { viewport } from '../viewport.svelte';

  let {
    title,
    icon: Icon,
    out = $bindable(false),
    sub,
    aside,
  }: {
    title: string;
    /** The view's icon, drawn in the accent colour before the title. */
    icon?: Component<{ class?: string }>;
    out?: boolean;
    sub?: Snippet;
    aside?: Snippet;
  } = $props();

  let heading = $state<HTMLElement | null>(null);

  $effect(() => {
    if (!heading) return;
    const watch = new IntersectionObserver((entries) => {
      const last = entries[entries.length - 1];
      if (last) out = !last.isIntersecting;
    });
    watch.observe(heading);
    return () => {
      watch.disconnect();
      out = false;
    };
  });
</script>

{#if !viewport.isPhone}
  <div data-page-title class="mb-1 pt-1">
    <div class="flex items-center gap-3">
      {#if Icon}<span class="shrink-0 text-accent"><Icon class="size-7" /></span>{/if}
      <h1
        bind:this={heading}
        class="min-w-0 flex-1 truncate font-content text-3xl leading-[1.2]"
        style="font-weight: var(--display-weight); letter-spacing: var(--display-track)"
      >
        {title}
      </h1>
      {#if aside}<div class="flex shrink-0 items-center gap-3">{@render aside()}</div>{/if}
    </div>
    {#if sub}<div class="mt-0.5 text-sm text-muted">{@render sub()}</div>{/if}
  </div>
{/if}
