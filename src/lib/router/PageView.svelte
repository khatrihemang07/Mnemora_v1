<!--
  PageView: draws the page for one address from the page cache, inside its own PageSlot. The router
  itself renders stubs (RouterRoot); this is where a page really mounts, once per slot, so the
  Module pager can hold two side by side. Wrap it in `{#key pathname}` to remount on a new address.
-->
<script lang="ts">
  import { cachedPage, loadPage } from './page-cache';
  import { PageSlot, providePageSlot } from './page-slot.svelte';

  interface Props {
    moduleId: string | undefined;
    pathname: string;
    search: string;
    active: boolean;
  }
  let { moduleId, pathname, search, active }: Props = $props();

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
</script>

{#if Page}<Page />{/if}
