<!--
  TitleBar: the integrated drag strip. macOS keeps its native traffic lights (overlay style,
  so the strip just leaves room for them); Windows and Linux get custom controls.
  A page top bar (`bar`) can centre a title over it (`center`) and shows its hairline only when `hairline`.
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
  class="relative flex shrink-0 items-center {bar
    ? `h-[50px] border-b transition-colors duration-(--dur) ease-out ${hairline ? 'border-line' : 'border-transparent'}`
    : 'h-(--titlebar-h)'}"
>
  {@render children?.()}
  <div data-tauri-drag-region class="h-full flex-1"></div>
  {#if center}
    <div class="pointer-events-none absolute inset-y-0 left-1/2 flex max-w-[44%] -translate-x-1/2 items-center justify-center">
      {@render center()}
    </div>
  {/if}
  {@render trailing?.()}
  {#if showControls}<WindowControls />{/if}
</div>
