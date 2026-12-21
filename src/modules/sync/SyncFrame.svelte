<!--
  SyncFrame: the chrome every Sync page shares (`fill` for a page that scrolls inside itself): the page title with "Sync now", and the Devices ·
  Conflicts · Sync log tabs under it. Each tab is a route, so choosing one navigates.
-->
<script lang="ts">
  import { createQuery } from '@tanstack/svelte-query';
  import type { Snippet } from 'svelte';
  import RadioTower from '~icons/lucide/radio-tower';
  import RefreshCw from '~icons/lucide/refresh-cw';
  import { commands } from '../../lib/ipc/bindings';
  import Button from '../../lib/ui/Button.svelte';
  import PageHeader from '../../lib/ui/PageHeader.svelte';
  import Tabs from '../../lib/ui/Tabs.svelte';
  import { moduleContext } from '../../shell/module-context';
  import { attentionQuery, syncQuery } from './queries';
  import { isMobileOs } from '../../lib/platform';
  import { defaultWheelBlocked, wheelPager } from '../../lib/wheel-pager';
  import { neighbourTab, pathForTab, type SyncTab, tabsWithCounts } from './tabs';

  let { tab, fill = false, children }: { tab: SyncTab; fill?: boolean; children: Snippet } = $props();

  const sync = createQuery(() => syncQuery);
  // The pill on Conflicts: how many wait for the person.
  const attention = createQuery(() => attentionQuery);
  // Nothing to sync with until the first pairing.
  let panel = $state<HTMLElement | null>(null);
  // A two-finger sideways swipe drags the panel with the fingers and slides to the next or previous
  // tab (each tab is a route, so the new page plays the slide-in: `id`).
  const trackpad = wheelPager({
    axis: 'x',
    id: 'sync-tabs',
    target: (step) => neighbourTab(tab, step) ?? undefined,
    here: () => tab,
    surface: () => panel,
    neighbours: () => ({ prev: neighbourTab(tab, -1) !== null, next: neighbourTab(tab, 1) !== null }),
    onstep: (step) => {
      const to = neighbourTab(tab, step);
      if (to) moduleContext.navigate(pathForTab(to));
    },
    blocked: defaultWheelBlocked,
  });
  const alone = $derived((sync.data?.paired_devices ?? 0) === 0);
</script>

<div
  data-sync
  {@attach isMobileOs ? undefined : trackpad}
  data-page-scroller={fill ? undefined : `sync:${tab}`}
  class="selectable h-full {fill ? 'flex flex-col' : 'overflow-y-auto px-(--pad) pt-(--page-top) pb-(--pad)'}"
>
  <!-- `fill`: the page scrolls inside itself at full width, so the padding is on the parts, not the frame. -->
  <div class={fill ? 'shrink-0 px-(--pad) phone:pt-(--page-top) empty:hidden' : 'contents'}>
  <PageHeader title="Sync" icon={RadioTower} hue="--hue-sync">
    {#snippet actions()}
      <Button
        variant="ghost"
        size="sm"
        class="phone:h-8 phone:min-w-8 phone:px-0"
        disabled={alone}
        aria-label="Sync now"
        onclick={() => void commands.syncNow()}
      >
        <RefreshCw class="size-3.5 phone:size-4" />
        <span class="phone:sr-only">Sync now</span>
      </Button>
    {/snippet}
  </PageHeader>
  </div>
  <div class={fill ? 'min-h-0 flex-1 desktop:pt-(--page-top)' : 'page-column'}>
    <Tabs
      value={tab}
      tabs={tabsWithCounts(attention.data?.conflicts ?? 0)}
      label="Sync pages"
      hue="--hue-sync"
      onHue="--on-hue-sync"
      {fill}
      onchange={(t) => moduleContext.navigate(pathForTab(t))}
    >
      <div bind:this={panel} class={fill ? 'flex h-full min-h-0 flex-1 flex-col' : ''}>{@render children()}</div>
    </Tabs>
  </div>
</div>
