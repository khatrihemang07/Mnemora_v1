<!--
  PageHeader: the page title in the display font, plus an optional actions slot.
  Desktop: hands the title to the shell's top bar (next to the sidebar toggle), renders nothing here.
  Phone: renders a large title at the top of the content.
  An optional `icon` (with its Module `hue`) is drawn before the title on both. An optional `heading`
  snippet replaces icon and title with the page's own (a List's emoji and click-to-rename title).
  `moduleActions` asks the desktop top bar to also show the buttons other Modules offer ("New entry"
  and "New task"); a phone has no top bar, so it ignores it.
  On a phone the title row is marked `data-view-swipe` (a Module that switches views by swiping the
  title listens for it) and a bar the Module pinned (`pageHeader.phoneBar`) follows it.
-->
<script lang="ts">
  import type { Component, Snippet } from 'svelte';
  import EnvBadge from './EnvBadge.svelte';
  import { viewport } from '../viewport.svelte';
  import { pageHeader } from './page-header.svelte';

  let {
    title,
    icon: Icon,
    hue,
    actions,
    heading,
    moduleActions,
  }: {
    title: string;
    icon?: Component<{ class?: string }>;
    hue?: string;
    actions?: Snippet;
    heading?: Snippet;
    moduleActions?: true;
  } = $props();

  $effect(() => {
    if (viewport.isPhone) return;
    return pageHeader.set({ title, icon: Icon, hue, actions, heading, moduleActions });
  });
</script>

{#if viewport.isPhone}
  <div class="mb-3 flex items-center justify-between gap-3" data-view-swipe style:touch-action="pan-y">
    <div class="flex min-w-0 items-center gap-2">
      {#if heading}
        {@render heading()}
      {:else}
      {#if Icon}
        <span class="shrink-0" style={hue ? `color: var(${hue})` : undefined}><Icon class="size-6" /></span>
      {/if}
      <h1 class="font-content text-2xl" style="font-weight: var(--display-weight)">{title}</h1>
      {/if}
      {#if pageHeader.env}<EnvBadge env={pageHeader.env} />{/if}
    </div>
    <!-- One group, so several actions sit together on the right rather than spread out. -->
    {#if actions}<div data-no-view-swipe class="flex items-center gap-1">{@render actions()}</div>{/if}
  </div>
  {#if pageHeader.phoneBar}{@render pageHeader.phoneBar()}{/if}
{/if}
