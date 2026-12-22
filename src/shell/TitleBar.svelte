<!--
  TitleBar: the integrated drag strip. macOS keeps its native traffic lights (overlay style,
  so the strip just leaves room for them); Windows and Linux get custom controls.
  A page top bar (`bar`) can centre a title in it (`center`) and shows its hairline only when
  `hairline`. The centred title stays in the middle while both sides fit in their halves and moves
  over, never under them, where one does not (a narrow window).
-->
<script lang="ts">
  import type { Snippet } from 'svelte';
  import { inTauriWindow, os } from '../lib/platform';
  import WindowControls from './WindowControls.svelte';

  interface Props {
    children?: Snippet;
    /** Content after the drag spacer, e.g. page actions. */
    trailing?: Snippet;
    controls?: boolean;
    /** Page top bar: 50px with a bottom hairline. */
    bar?: boolean;
    /** Whether the hairline shows: a page's top bar draws it only once content has scrolled under it. */
    hairline?: boolean;
    /** Content centred in the bar over the rest (a page's collapsed title); it takes no pointer events. */
    center?: Snippet;
  }
  let { children, trailing, controls = false, bar = false, hairline = true, center }: Props = $props();
  const showControls = $derived(controls && (os === 'windows' || os === 'linux') && inTauriWindow());
</script>

<div
  data-tauri-drag-region
  class="shrink-0 items-center {center ? 'grid grid-cols-[1fr_auto_1fr]' : 'flex'} {bar
    ? `h-[50px] border-b transition-colors duration-(--dur) ease-out ${hairline ? 'border-line' : 'border-transparent'}`
    : 'h-(--titlebar-h)'}"
>
  <!-- With no centred title the two sides are not boxes of their own (`contents`). -->
  <div data-tauri-drag-region class={center ? 'flex h-full items-center' : 'contents'}>
    {@render children?.()}
  </div>
  {#if center}
    <div class="pointer-events-none flex max-w-64 min-w-0 items-center justify-center overflow-hidden px-2">
      {@render center()}
    </div>
  {:else}
    <div data-tauri-drag-region class="h-full flex-1"></div>
  {/if}
  <div data-tauri-drag-region class={center ? 'flex h-full items-center justify-end' : 'contents'}>
    {@render trailing?.()}
    {#if showControls}<WindowControls />{/if}
  </div>
</div>
