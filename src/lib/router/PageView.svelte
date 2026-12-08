<!--
  PageView: draws the page for one address from the page cache, inside its own PageSlot. The router
  itself renders stubs (RouterRoot); this is where a page really mounts, once per slot, so the
  Module pager can hold two side by side. Wrap it in `{#key pathname}` to remount on a new address.
-->
<script lang="ts">
  import CloudOff from '~icons/lucide/cloud-off';
  import Button from '../ui/Button.svelte';
  import EmptyState from '../ui/EmptyState.svelte';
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

  const slot = new PageSlot({
      moduleId: () => moduleId,
      active: () => active,
      pathname: () => pathname,
      search: () => search,
      savedScroll: (key) => (moduleId !== undefined && scroll ? scroll.get(moduleId, key) : null),
  });
  providePageSlot(slot);

  // The router warms the cache before it changes address, but a neighbour's page, or the first one
  // at start-up, may still be on its way.
  let arrived = $state(0);
  /** The page's code could not be fetched; Try again runs the effect once more. */
  let failed = $state(false);
  const Page = $derived.by(() => {
    void arrived;
    return cachedPage(pathname);
  });
  $effect(() => {
    void arrived;
    if (Page) return;
    let stale = false;
    failed = false;
    void loadPage(pathname).then((loaded) => {
      if (stale) return;
      if (loaded) arrived++;
      else failed = true;
    });
    return () => {
      stale = true;
    };
  });

  let host = $state<HTMLElement | null>(null);
  // A scroller the page marks `data-page-scroller="<key>"` is put back where it was left.
  $effect(() => {
    if (host && scroll && moduleId !== undefined) return watchScrollers(host, moduleId, scroll, () => slot.landingCount);
  });
</script>

<!-- `contents`: no box of its own, so the page lays out as if it were the slot's child. -->
<div bind:this={host} class="contents">{#if Page}<Page
    />{:else if failed}<EmptyState icon={CloudOff} title="This page did not load">
      {#snippet action()}<Button onclick={() => arrived++}>Try again</Button>{/snippet}
    </EmptyState>{/if}</div>
