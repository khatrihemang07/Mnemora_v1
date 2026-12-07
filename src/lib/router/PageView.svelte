<!--
  PageView: draws the page for one address from the page cache, inside its own PageSlot. The router
  itself renders stubs (RouterRoot); this is where a page really mounts, once per slot, so the
  Module pager can hold two side by side. Wrap it in `{#key pathname}` to remount on a new address.
-->
<script lang="ts">
  import { cachedPage, loadPage } from './page-cache';
  import { watchScrollers } from './page-scroll';
  import type { PageScrollStore } from './page-scroll';
  import { PageSlot, providePageSlot } from './page-slot.svelte';

  interface Props {
    moduleId: string | undefined;
    pathname: string;
    search: string;
    active: boolean;
    /** Where the Module's scroll position is kept; none means the page's scrollers are not restored. */
    scroll?: PageScrollStore;
  }
  let { moduleId, pathname, search, active, scroll }: Props = $props();

  providePageSlot(
    new PageSlot({
      moduleId: () => moduleId,
      active: () => active,
      pathname: () => pathname,
      search: () => search,
    }),
  );

  // The router warms the cache before it changes address, but a neighbour's page, or the first one
  // at start-up, may still be on its way.
  let arrived = $state(0);
  const Page = $derived.by(() => {
    void arrived;
    return cachedPage(pathname);
  });
  $effect(() => {
    if (Page) return;
    let stale = false;
    void loadPage(pathname).then(() => {
      if (!stale) arrived++;
    });
    return () => {
      stale = true;
    };
  });

  let host = $state<HTMLElement | null>(null);
  // A scroller the page marks `data-page-scroller="<key>"` is put back where it was left.
  $effect(() => {
    if (host && scroll && moduleId !== undefined) return watchScrollers(host, moduleId, scroll);
  });
</script>

<!-- `contents`: no box of its own, so the page lays out as if it were the slot's child. -->
<div bind:this={host} class="contents">{#if Page}<Page />{/if}</div>
