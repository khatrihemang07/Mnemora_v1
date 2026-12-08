<!--
  The Sync log page (the Sync tab; the file keeps its old name): the log of what Sync did, kept forever and shared between devices.
  A note under the tabs sends Task and Entry changes to Activity. Serif day headings
  as in Todo's Done, newest first; filter chips (All · This device · each paired device); a session
  opens into its per-Module breakdown (counts, never content). A VirtualList draws the rows and asks
  Rust for the next page of 100 just before the end shows, so years of lines stay smooth. New lines
  are taken in at once while the list is at the top, otherwise when it is scrolled back there.
-->
<script lang="ts">
  import { createInfiniteQuery, createQuery, useQueryClient } from '@tanstack/svelte-query';
  import type { Component } from 'svelte';
  import ArrowLeftRight from '~icons/lucide/arrow-left-right';
  import Check from '~icons/lucide/check';
  import ChevronDown from '~icons/lucide/chevron-down';
  import Combine from '~icons/lucide/combine';
  import GitMerge from '~icons/lucide/git-merge';
  import Link from '~icons/lucide/link';
  import LogOut from '~icons/lucide/log-out';
  import Pause from '~icons/lucide/pause';
  import Pencil from '~icons/lucide/pencil';
  import Play from '~icons/lucide/play';
  import ShieldAlert from '~icons/lucide/shield-alert';
  import Unlink from '~icons/lucide/unlink';
  import UserPlus from '~icons/lucide/user-plus';
  import WifiOff from '~icons/lucide/wifi-off';
  import { clock } from '../../lib/time/clock.svelte';
  import { readCore } from '../../lib/settings/core';
  import { settingsQuery } from '../../lib/settings/queries';
  import type { SyncLogRow } from '../../lib/ipc/bindings';
  import { countLabel } from '../../lib/count-label';
  import DayHeading from '../../lib/ui/DayHeading.svelte';
  import EmptyState from '../../lib/ui/EmptyState.svelte';
  import EmptyLine from '../../lib/ui/EmptyLine.svelte';
  import ErrorBanner from '../../lib/ui/ErrorBanner.svelte';
  import FilterChips from '../../lib/ui/FilterChips.svelte';
  import ListRow from '../../lib/ui/ListRow.svelte';
  import Skeleton from '../../lib/ui/Skeleton.svelte';
  import VirtualList from '../../lib/ui/VirtualList.svelte';
  import { moduleContext } from '../../shell/module-context';
  import {
    SYNC_LOG_NOTE,
    type SyncLogItem,
    CHIP_ALL,
    chipsOf,
    chipStillThere,
    estimate,
    expandable,
    filterOf,
    itemsOf,
    localDate,
    TOP_PX,
  } from './sync-log';
  import { timeText } from './conflicts';
  import { syncLogQuery, devicesQuery, watchSyncLog, whileMounted } from './queries';
  import SyncFrame from './SyncFrame.svelte';

  const devices = createQuery(() => devicesQuery);
  const peers = $derived(devices.data?.peers ?? []);
  let picked = $state(CHIP_ALL);
  // A device that was forgotten cannot stay chosen.
  const chip = $derived(chipStillThere(picked, peers));
  const filter = $derived(filterOf(chip));

  const syncLog = createInfiniteQuery(() => syncLogQuery(filter));
  const rows = $derived(syncLog.data?.pages.flatMap((p) => p.rows) ?? []);
  const items = $derived(itemsOf(rows));
  const today = $derived(localDate(clock.now));
  $effect(() => clock.subscribe());

  const settings = createQuery(() => settingsQuery);
  const timeFormat = $derived(readCore(settings.data?.values).timeFormat);
  const client = useQueryClient();

  let open = $state<Record<string, boolean>>({});
  let list = $state<ReturnType<typeof VirtualList<SyncLogItem>> | null>(null);
  let atTop = true;
  let stale = false;

  const ICONS: Record<string, Component<{ class?: string }>> = {
    session: ArrowLeftRight,
    paired: Link,
    joined: UserPlus,
    left: LogOut,
    forgot: Unlink,
    renamed: Pencil,
    paused: Pause,
    resumed: Play,
    blocked: ShieldAlert,
    failed: WifiOff,
    conflict_raised: GitMerge,
    conflict_resolved: Check,
    lists_merged: Combine,
  };
  const iconOf = (row: SyncLogRow) => ICONS[row.kind] ?? ArrowLeftRight;

  /** Starts over from the newest page, so new lines show without reloading every page scrolled past. */
  function takeInNew() {
    stale = false;
    const key = ['sync', 'log'];
    client.setQueryData([...key, filter], (data: typeof syncLog.data) =>
      data ? { pages: data.pages.slice(0, 1), pageParams: data.pageParams.slice(0, 1) } : data,
    );
    void client.invalidateQueries({ queryKey: key });
  }

  $effect(() =>
    whileMounted(() =>
      watchSyncLog(() => {
        if (atTop) takeInNew();
        else stale = true;
      }),
    ),
  );

  function viewed(top: number) {
    atTop = top < TOP_PX;
    if (atTop && stale) takeInNew();
  }

  function more() {
    if (syncLog.hasNextPage && !syncLog.isFetchingNextPage) void syncLog.fetchNextPage();
  }

  function choose(next: string) {
    picked = next;
    atTop = true;
    list?.releaseAnchor();
  }
</script>

<SyncFrame tab="log" fill>
  <div class="flex h-full min-h-0 flex-col" data-sync-log>
    <!-- The note, chips and states sit in the centred column; the list below scrolls at full width. -->
    <div class="shrink-0 overflow-y-hidden px-(--pad) [scrollbar-gutter:stable]">
      <div class="page-column">
        <p class="mb-2 font-content text-sm text-muted" data-sync-log-note>
          {SYNC_LOG_NOTE.text}
          <button
            type="button"
            class="cursor-pointer rounded-sm font-medium text-hue-sync underline-offset-2 hover:underline"
            onclick={() => moduleContext.navigate(SYNC_LOG_NOTE.path)}
          >
            {SYNC_LOG_NOTE.link}
          </button>
        </p>
        {#if peers.length > 0}
          <FilterChips
            class="mb-2"
            label="Whose log"
            hue="--hue-sync"
            options={chipsOf(peers)}
            value={chip}
            onchange={choose}
          />
        {/if}
        {#if syncLog.isError}
          <ErrorBanner error={syncLog.error} onretry={() => syncLog.refetch()} />
        {:else if syncLog.isPending}
          <Skeleton class="h-32 w-full" />
        {:else if items.length === 0 && chip === CHIP_ALL}
          <EmptyState
            icon={ArrowLeftRight}
            hue="--hue-sync"
            title="Nothing in the Sync log yet"
            description="Each time this device syncs with another, it is listed here."
          />
        {:else if items.length === 0}
          <EmptyLine>Nothing here for that device yet. Pick All to see every device.</EmptyLine>
        {/if}
      </div>
    </div>
    {#if !syncLog.isError && !syncLog.isPending && items.length > 0}
      <div class="min-h-0 flex-1">
        <VirtualList
          bind:this={list}
          scrollKey="sync-log"
          {items}
          getKey={(item) => item.key}
          estimateSize={(item) => estimate(item, item.kind === 'row' && open[item.row.id] === true)}
          onnearend={more}
          nearEnd={40}
          onviewport={viewed}
          isSticky={(item) => item.kind === 'day'}
          class="h-full px-(--pad)"
          columnClass="page-column"
        >
          {#snippet pinned(item)}
            {#if item.kind === 'day'}{@render dayHeading(item.date, item.count)}{/if}
          {/snippet}
          {#snippet row(item)}
            {#if item.kind === 'day'}
              {@render dayHeading(item.date, item.count)}
            {:else}
              {@const r = item.row}
              {@const Icon = iconOf(r)}
              <ListRow divided={item.divided} data-sync-log-row={r.id} data-kind={r.kind} class="flex items-start gap-3">
                  <span
                    class="mt-px grid size-8 shrink-0 place-items-center rounded-sm bg-hue-sync-soft text-hue-sync"
                  >
                    <Icon class="size-4" />
                  </span>
                  <div class="min-w-0 flex-1 pt-1">
                    {#if expandable(r)}
                      <button
                        type="button"
                        class="flex w-full cursor-pointer items-start gap-1.5 rounded-sm text-left"
                        aria-expanded={open[r.id] === true}
                        onclick={() => (open[r.id] = !open[r.id])}
                      >
                        <span class="min-w-0 flex-1">{@render sentence(r)}</span>
                        <ChevronDown
                          class="mt-0.5 size-4 shrink-0 text-faint transition-transform duration-(--dur) {open[r.id] ? 'rotate-180' : ''}"
                        />
                      </button>
                      {#if open[r.id]}
                        <p class="mt-1 font-content text-sm text-muted" data-breakdown>{r.breakdown}</p>
                      {/if}
                    {:else}
                      {@render sentence(r)}
                      {#if r.link === 'conflicts'}
                        <span class="text-faint"> · </span>
                        <button
                          type="button"
                          class="cursor-pointer rounded-sm font-medium text-hue-sync hover:underline"
                          onclick={() => moduleContext.navigate('/sync/conflicts')}
                        >
                          Review
                        </button>
                      {/if}
                    {/if}
                  </div>
                  <span class="shrink-0 pt-1 text-sm text-faint tabular-nums">
                    {timeText(r.at, timeFormat)}
                  </span>
              </ListRow>
            {/if}
          {/snippet}
        </VirtualList>
      </div>
    {/if}
  </div>
</SyncFrame>

{#snippet dayHeading(date: string, count: number)}
  <DayHeading {date} {today} summary={countLabel(count, 'event')} />
{/snippet}

{#snippet sentence(r: SyncLogRow)}
  <span class="font-content wrap-anywhere">
    {#each r.text as piece, i (i)}{#if piece.strong}<b class="font-semibold">{piece.text}</b>{:else}{piece.text}{/if}{/each}
    {#if r.on}<span class="text-faint"> · on {r.on}</span>{/if}
  </span>
{/snippet}
