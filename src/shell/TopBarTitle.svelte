<!--
  TopBarTitle: a page's small title in the desktop top bar. `left` (a page with no big title of its
  own) sits after the buttons; `centre` (a page with `PageTitle`) is the collapsed big title: the
  view's icon in the accent colour and the name in 14px semibold, with the page's grey `subline`
  under it. It fades in once the big title has scrolled out and fades out again on the way back.
-->
<script lang="ts">
  import { topBarTitleShown, type PageHeaderEntry } from '../lib/ui/page-header.svelte';

  let { entry, variant }: { entry: PageHeaderEntry; variant: 'left' | 'centre' } = $props();
  const Icon = $derived(entry.icon);
  const shown = $derived(topBarTitleShown(entry.titleOut));
</script>

{#if variant === 'centre'}
  <div
    class="flex min-w-0 flex-col items-center transition-opacity duration-(--dur) ease-out {shown ? '' : 'opacity-0'}"
    aria-hidden={shown ? undefined : true}
    inert={!shown}
  >
    <div class="flex min-w-0 items-center gap-1.5">
      {#if entry.glyph}
        {@render entry.glyph()}
      {:else if Icon}
        <span class="shrink-0 text-accent"><Icon class="size-4" /></span>
      {/if}
      <h1 class="truncate font-content text-sm leading-5 font-semibold">{entry.title}</h1>
    </div>
    {#if entry.subline}
      <div class="max-w-full truncate text-xs leading-4 text-muted">{@render entry.subline()}</div>
    {/if}
  </div>
{:else}
  <div
    class="flex min-w-0 items-center transition-opacity duration-(--dur) ease-out {shown ? '' : 'pointer-events-none opacity-0'}"
    aria-hidden={shown ? undefined : true}
  >
    {#if Icon}
      <span class="ml-2 shrink-0" style={entry.hue ? `color: var(${entry.hue})` : undefined}>
        <Icon class="size-4.5" />
      </span>
    {/if}
    <h1
      class="ml-2 truncate font-content text-lg"
      style="font-weight: var(--display-weight); letter-spacing: var(--display-track)"
    >
      {entry.title}
    </h1>
  </div>
{/if}
