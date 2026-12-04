<!--
  ActivityPage: everything done in every Module, newest first, on every device. One timeline with a
  filter bar; day headings stick to the top while their rows are read; two-line rows; bursts on one
  item fold. Clicking a row opens that item's History beside the list (a Sheet on a phone). A
  VirtualList draws the rows and asks Rust for the next page just before the end shows. New rows never
  shift what is being read: when the list is at the top they slide in at once, otherwise a "↑ N new"
  pill counts them (the newest page is read again on every change) and takes them in on a click.
  States: Skeleton rows while loading, "Nothing matches · Clear filters", a first-open explainer card (the first line of the list, so it scrolls away).
-->
<script lang="ts">
  import { createInfiniteQuery, createQuery, useQueryClient } from '@tanstack/svelte-query';
  import ArrowUp from '~icons/lucide/arrow-up';
  import History from '~icons/lucide/history';
  import Search from '~icons/lucide/search';
  import SlidersHorizontal from '~icons/lucide/sliders-horizontal';
  import { untrack } from 'svelte';
  import ActivityRow from '../../lib/activity/ActivityRow.svelte';
  import { activityFocus } from '../../lib/activity/focus.svelte';
  import ItemHistoryPanel from '../../lib/activity/ItemHistoryPanel.svelte';
  import { optionsQuery } from '../../lib/activity/queries';
  import { type ItemRef, type ActivityRowView, commands } from '../../lib/ipc/bindings';
  import { unwrap } from '../../lib/ipc/unwrap';
  import { readCore } from '../../lib/settings/core';
  import { settingsQuery } from '../../lib/settings/queries';
  import { clock } from '../../lib/time/clock.svelte';
  import Button from '../../lib/ui/Button.svelte';
  import Card from '../../lib/ui/Card.svelte';
  import { countLabel } from '../../lib/count-label';
  import DayHeading from '../../lib/ui/DayHeading.svelte';
  import EmptyLine from '../../lib/ui/EmptyLine.svelte';
  import EmptyState from '../../lib/ui/EmptyState.svelte';
  import ErrorBanner from '../../lib/ui/ErrorBanner.svelte';
  import IconButton from '../../lib/ui/IconButton.svelte';
  import PageHeader from '../../lib/ui/PageHeader.svelte';
  import Pill from '../../lib/ui/Pill.svelte';
  import Skeleton from '../../lib/ui/Skeleton.svelte';
  import VirtualList from '../../lib/ui/VirtualList.svelte';
  import { viewport } from '../../lib/viewport.svelte';
  import { routeForLink } from '../../shell/deep-links';
  import { moduleContext } from '../../shell/module-context';
  import { modules } from '../../shell/registry';
  import { useResolveConflict } from '../../shell/resolve-conflict.svelte';
  import BurstRow from './BurstRow.svelte';
  import FilterBar from './FilterBar.svelte';
  import {
    type ActivityFilters,
    clearFilters,
    isFiltered,
    NO_FILTERS,
    parseSaved,
    serialize,
    stillThere,
    toQuery,
  } from './filters';
  import { openPathOf } from './open';
  import { activityHeadQuery, activityListQuery } from './queries';
  import {
    dataWithChangedRows,
    estimate,
    itemsOf,
    localDate,
    mergeDays,
    newerThan,
    removesRows,
    sameRows,
    TOP_PX,
    type TimelineItem,
    withChangedRows,
  } from './timeline';

  const FILTERS_KEY = 'core.activity_filters';
  const EXPLAINER_KEY = 'core.activity_explainer_seen';

  const client = useQueryClient();
  const settings = createQuery(() => settingsQuery);
  const options = createQuery(() => optionsQuery);
  const core = $derived(readCore(settings.data?.values));
  const today = $derived(localDate(clock.now));

  // Ticks "Today" over midnight.
  $effect(() => clock.subscribe());

  // The filters are saved on this device: read once the Settings are in, written when they change.
  let filters = $state<ActivityFilters>(NO_FILTERS);
  let ready = $state(false);
  let saved = '';
  $effect(() => {
    const values = settings.data?.values;
    if (ready || !values) return;
    saved = typeof values[FILTERS_KEY] === 'string' ? (values[FILTERS_KEY] as string) : '';
    filters = parseSaved(saved);
    ready = true;
  });
  // A Module, kind or device that no longer exists would show nothing: dropped once the options are in.
  $effect(() => {
    const known = options.data;
    if (!ready || !known) return;
    const kept = stillThere(untrack(() => filters), known);
    if (serialize(kept) !== serialize(untrack(() => filters))) filters = kept;
  });

  function change(next: ActivityFilters) {
    filters = next;
    const text = serialize(next);
    // What was typed in the search field is not kept, so a typing pause is not a change to save.
    if (text === saved) return;
    saved = text;
    void commands.settingsSave([{ key: FILTERS_KEY, value: text }]);
  }

  const query = $derived(toQuery(filters, options.data?.kinds ?? [], today));
  const enabled = $derived(ready && options.isSuccess);
  const list = createInfiniteQuery(() => ({ ...activityListQuery(query), enabled }));
  const head = createQuery(() => ({ ...activityHeadQuery(query), enabled }));

  const days = $derived(mergeDays(list.data?.pages ?? []));
  let opened = $state<Set<string>>(new Set());
  // The first-open explainer, dismissed for good on this device. It is the list's first line.
  const explainer = $derived(settings.isSuccess && settings.data.values[EXPLAINER_KEY] !== true);
  const items = $derived(itemsOf(days, opened, explainer));
  const total = $derived(days.reduce((n, d) => n + d.rows.length, 0));
  const oneModule = $derived(filters.module !== 'all');
  const filtered = $derived(isFiltered(filters));

  // "↑ N new": rows of the newest page newer than the newest row the list was drawn from.
  const first = $derived(list.data?.pages[0]);
  const fresh = $derived(first ? newerThan(first.top, head.data) : 0);
  // The snapshot no longer matches the newest page: rows were added, or taken away (Undo, a sync).
  const stale = $derived(!!first && !!head.data && !sameRows(first, head.data));
  let away = $state(false);
  let listRef = $state<ReturnType<typeof VirtualList<TimelineItem>> | null>(null);

  /** Starts over from the newest page, so new rows show without reloading every page read. */
  function takeInNew() {
    client.setQueryData(activityListQuery(query).queryKey, (data: typeof list.data) =>
      data ? { pages: data.pages.slice(0, 1), pageParams: data.pageParams.slice(0, 1) } : data,
    );
    void list.refetch();
  }
  // An empty list has no scroll position, so nothing is being read.
  $effect(() => {
    if (total === 0) away = false;
  });
  // Rows taken away (Empty, Undo, a sync) never stay on screen.
  const removed = $derived(!!first && !!head.data && removesRows(first, head.data));
  // At the top the new rows slide in at once; scrolled down the pill waits to be asked, but only
  // for rows that were added.
  // Every new head result is another chance: a burst of changes makes more than one, and the list
  // may have been read between two of them, so the snapshot can still be behind the newest page
  // with `stale` unchanged (still true) after the list was taken in.
  $effect(() => {
    void head.dataUpdatedAt;
    if (!stale || (away && !removed)) return;
    untrack(() => {
      listRef?.releaseAnchor();
      takeInNew();
    });
  });
  // A row that changed where it stands (a Conflict resolved on another device) is corrected in place
  // at once, scrolled or not: a stale "waiting for you" must not stay until the page is reopened.
  $effect(() => {
    const pages = list.data?.pages;
    const newest = head.data;
    if (!pages || !newest) return;
    if (withChangedRows(pages, newest) === pages) return;
    // Corrected from what the cache holds when this runs, not from `pages`: a list that was just
    // read again must not be put back to the rows it had.
    untrack(() =>
      client.setQueryData(activityListQuery(query).queryKey, (data: typeof list.data) =>
        dataWithChangedRows(data, newest),
      ),
    );
  });
  function viewed(offset: number) {
    away = offset >= TOP_PX;
  }
  function showNew() {
    takeInNew();
    listRef?.scrollToOffset(0);
  }

  function more() {
    if (list.hasNextPage && !list.isFetchingNextPage) void list.fetchNextPage();
  }

  function dismissExplainer() {
    void commands.settingsSave([{ key: EXPLAINER_KEY, value: true }]);
  }

  // History beside the list, for the item of the row that was clicked.
  let picked = $state<ItemRef | null>(null);
  // The row that was clicked is the one that shades: two rows of one item show the same History.
  let pickedKey = $state<string | null>(null);
  function select(row: ActivityRowView) {
    const same = pickedKey === row.key;
    picked = same ? null : row.item;
    pickedKey = same ? null : row.key;
  }
  // "Show only this in the list": the list keeps the item's rows, with a chip to take it off.
  function showOnly(item: ItemRef, title: string) {
    change({ ...filters, item, itemTitle: title });
    picked = null;
    pickedKey = null;
  }
  function open(row: ActivityRowView) {
    moduleContext.navigate(openPathOf(row, (link) => routeForLink(link, modules)));
  }
  const resolve = useResolveConflict();

  // "See it in Activity →" from another page: this page shows that one item (on top of the saved
  // filters, which are neither lost nor changed: they come back when the chip is taken off).
  $effect(() => {
    const asked = activityFocus.pending;
    if (!asked || !ready) return;
    activityFocus.pending = null;
    filters = { ...NO_FILTERS, item: asked.item, itemTitle: asked.title };
    picked = null;
    pickedKey = null;
  });

  let phone = $state({ search: false, sheet: false });
</script>

{#snippet explainerCard()}
  <div class="mb-2" data-activity-explainer>
    <Card>
      <div class="flex items-start gap-3">
        <span
          class="grid size-8 shrink-0 place-items-center rounded-sm bg-[color-mix(in_oklch,var(--hue-settings)_16%,transparent)] text-hue-settings"
        >
          <History class="size-4" />
        </span>
        <div class="min-w-0 flex-1">
          <p class="font-semibold text-ink">This is your Activity</p>
          <p class="mb-2 text-sm text-muted">
            Everything you do in Mnemora, on every device, newest first. Tasks and Entries you had
            before today show once, on the day they were made, marked “Already existed”.
          </p>
          <Button size="sm" onclick={dismissExplainer}>Got it</Button>
        </div>
      </div>
    </Card>
  </div>
{/snippet}

<div class="flex h-full min-h-0 selectable" data-activity>
  <div class="flex min-h-0 min-w-0 flex-1 flex-col">
    <!-- Phone shows a large title here; on desktop PageHeader renders nothing and the box collapses. -->
    <div class="shrink-0 px-(--pad) pt-(--pad) empty:hidden">
    <PageHeader title="Activity" icon={History} hue="--hue-settings">
      {#snippet actions()}
        {#if viewport.isPhone}
          <IconButton
            icon={Search}
            label="Search Activity"
            class="phone:size-11"
            onclick={() => (phone.search = !phone.search)}
          />
          <IconButton
            icon={SlidersHorizontal}
            label="Filters"
            class="phone:size-11"
            onclick={() => (phone.sheet = true)}
          />
        {/if}
      {/snippet}
    </PageHeader>
    </div>

    <!-- The filter bar stays in the centred column; the list below scrolls at full width (the
      scrollbar sits at the window edge) with its own column inside. -->
    <div class="flex min-h-0 flex-1 flex-col">
      <div class="shrink-0 px-(--pad) pb-2 desktop:pt-(--page-top)">
        <div class="page-column">
        <FilterBar
          {filters}
          options={options.data}
          {today}
          weekStart={core.weekStart}
          onchange={change}
          bind:phone
        />
        </div>
      </div>

      <div class="relative min-h-0 flex-1">
        {#if list.isError}
          <div class="page-column px-(--pad)"><ErrorBanner error={list.error} onretry={() => list.refetch()} /></div>
        {:else if !enabled || list.isPending}
          <div class="page-column flex flex-col gap-3 px-(--pad) pt-2" data-activity-loading>
            {#each [0, 1, 2, 3, 4, 5] as n (n)}
              <div class="flex items-start gap-3">
                <Skeleton class="size-8 shrink-0" />
                <div class="flex flex-1 flex-col gap-2">
                  <Skeleton class={n % 2 ? 'h-4 w-2/3' : 'h-4 w-1/2'} />
                  <Skeleton class="h-3 w-3/4" />
                </div>
              </div>
            {/each}
          </div>
        {:else if total === 0}
          <div class="page-column px-(--pad)">
          {#if explainer}{@render explainerCard()}{/if}
          {#if filtered}
            <EmptyLine data-activity-nothing>
              Nothing matches these filters.
              <button
                type="button"
                class="cursor-pointer rounded-sm font-semibold text-muted underline-offset-2 hover:underline"
                onclick={() => change(clearFilters({ ...filters, range: 'any', words: '' }))}
              >
                Clear filters
              </button>
            </EmptyLine>
          {:else}
            <EmptyState
              icon={History}
              hue="--hue-settings"
              title="Nothing here yet"
              description="What you do in Mnemora, on every device, shows up here."
            />
          {/if}
          </div>
        {:else}
          <VirtualList
            bind:this={listRef}
            {items}
            getKey={(item) => item.key}
            estimateSize={(item) => estimate(item)}
            onnearend={more}
            nearEnd={20}
            onviewport={viewed}
            isSticky={(item) => item.kind === 'day'}
            class="h-full px-(--pad)"
            columnClass="page-column"
          >
            {#snippet pinned(item)}
              {#if item.kind === 'day'}
                <DayHeading date={item.date} {today} summary={countLabel(item.count, 'change')} />
              {/if}
            {/snippet}
            {#snippet row(item)}
              {#if item.kind === 'explainer'}
                {@render explainerCard()}
              {:else if item.kind === 'day'}
                <DayHeading date={item.date} {today} summary={countLabel(item.count, 'change')} />
              {:else if item.kind === 'burst'}
                <BurstRow
                  rows={item.rows}
                  open={item.open}
                  divided={item.divided}
                  timeFormat={core.timeFormat}
                  {oneModule}
                  ontoggle={() => {
                    const next = new Set(opened);
                    if (!next.delete(item.key)) next.add(item.key);
                    opened = next;
                  }}
                />
              {:else}
                <ActivityRow
                  row={item.row}
                  sources={options.data?.sources}
                  timeFormat={core.timeFormat}
                  {oneModule}
                  nested={item.nested}
                  divided={item.divided}
                  selected={pickedKey === item.row.key}
                  onselect={select}
                  onresolve={resolve}
                />
              {/if}
            {/snippet}
          </VirtualList>
          {#if fresh > 0 && away}
            <!-- Inside the column's right edge, not the window's (slice 3c moves it to the gutter rail). -->
            <div class="pointer-events-none absolute inset-0 z-10 px-(--pad)">
              <div class="page-column relative h-full">
                <Pill icon={ArrowUp} class="pointer-events-auto absolute top-2 right-2" onclick={showNew}>
                  {fresh >= 50 ? '50+' : fresh} new
                </Pill>
              </div>
            </div>
          {/if}
        {/if}
      </div>
    </div>
  </div>

  {#if picked}
    <ItemHistoryPanel
      item={picked}
      timeFormat={core.timeFormat}
      onclose={() => {
        picked = null;
        pickedKey = null;
      }}
      onopen={open}
      onresolve={resolve}
      onfilter={showOnly}
    />
  {/if}
</div>
