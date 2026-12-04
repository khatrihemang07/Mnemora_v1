<!--
  PageRail: the rail of floating pills (Today, N new, Back to results) laid over a scrolling page:
  one column at the page column's right edge, inside the column by default and in the gutter beside
  it once the area is wide enough (`RAIL_OUTSIDE`, for the Page width setting). The whole overlay
  never takes clicks; give each pill `pointer-events-auto`. The children are the rail's pills.
  Used by the Journal and Activity.
-->
<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { PageWidth } from '../settings/core';
  import { RAIL_OUTSIDE } from '../settings/page-width';

  let { pageWidth, children }: { pageWidth: PageWidth; children: Snippet } = $props();
</script>

<div class="@container pointer-events-none absolute inset-0 z-10 px-(--pad)">
  <div class="relative page-column h-full">
    <!-- `w-max` keeps a pill from being squeezed. -->
    <div class="absolute inset-y-0 right-0 flex w-max flex-col items-end {RAIL_OUTSIDE[pageWidth]}">
      {@render children()}
    </div>
  </div>
</div>
