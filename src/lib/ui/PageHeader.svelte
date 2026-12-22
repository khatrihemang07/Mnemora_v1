<!--
  PageHeader: the page title in the display font, plus an optional actions slot.
  Desktop: hands the title to the shell's top bar (next to the sidebar toggle), renders nothing here.
  Phone: renders a large title at the top of the content.
  An optional `icon` (with its Module `hue`) is drawn before the title on both. An optional `heading`
  snippet replaces icon and title with the page's own (a List's emoji and click-to-rename title).
  A page with its own big title (`PageTitle`) passes `titleOut`: the top bar's small title then fades in
  only once the big one has scrolled out of view, centred in the bar with the page's `subline` (a grey
  line, e.g. a Task count) under it.
  An optional `back` ({label, onclick}) draws a ← before the title (phone here, the top bar on desktop).
  `moduleActions` asks the desktop top bar to also show the buttons other Modules offer ("New entry"
  and "New task"); a phone has no top bar, so it ignores it.
  A page held beside the current one while the Module pager drags (not `active`) leaves the desktop
  top bar alone.
-->
<script lang="ts">
  import type { Component, Snippet } from 'svelte';
  import ArrowLeft from '~icons/lucide/arrow-left';
  import EnvBadge from './EnvBadge.svelte';
  import IconButton from './IconButton.svelte';
  import { viewport } from '../viewport.svelte';
  import { usePageSlot } from '../router/page-slot.svelte';
  import { pageHeader } from './page-header.svelte';

  const slot = usePageSlot();

  let {
    title,
    icon: Icon,
    hue,
    actions,
    heading,
    moduleActions,
    back,
    titleOut,
    glyph,
    subline,
  }: {
    title: string;
    icon?: Component<{ class?: string }>;
    hue?: string;
    actions?: Snippet;
    heading?: Snippet;
    moduleActions?: true;
    back?: { label: string; onclick: () => void };
    titleOut?: boolean;
    glyph?: Snippet;
    subline?: Snippet;
  } = $props();

  $effect(() => {
    if (viewport.isPhone || !slot.active) return;
    return pageHeader.set({ title, icon: Icon, hue, actions, heading, moduleActions, back, titleOut, glyph, subline });
  });
</script>

{#if viewport.isPhone}
  <div class="mb-3 flex items-center justify-between gap-3">
    <div class="flex min-w-0 items-center gap-2">
      {#if back}
        <IconButton icon={ArrowLeft} label={back.label} class="-ml-2 size-11 shrink-0" onclick={back.onclick} />
      {/if}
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
    {#if actions}<div class="flex items-center gap-1">{@render actions()}</div>{/if}
  </div>
{/if}
