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
  import { pathForTab, type SyncTab, tabsWithCounts } from './tabs';

  let { tab, fill = false, children }: { tab: SyncTab; fill?: boolean; children: Snippet } = $props();

  const sync = createQuery(() => syncQuery);
  // The pill on Conflicts: how many wait for the person.
  const attention = createQuery(() => attentionQuery);
  // Nothing to sync with until the first pairing.
  const alone = $derived((sync.data?.paired_devices ?? 0) === 0);
</script>

<div
  data-sync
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
      {@render children()}
    </Tabs>
  </div>
</div>
