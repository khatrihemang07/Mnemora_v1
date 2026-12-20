<!--
  ActivityPage: everything done in every Module, newest first, on every device. One timeline with a
  filter bar; day headings stick to the top while their rows are read; two-line rows; bursts on one
  item fold. Clicking a row opens that item's History beside the list (a Sheet on a phone). A
  VirtualList draws the rows and asks Rust for the next page just before the end shows. New rows never
  shift what is being read: when the list is at the top they slide in at once, otherwise a "↑ N new"
  pill counts them (the newest page is read again on every change) and takes them in on a click.
  Rows read like the Journal's Entries (time column, small icon, title). The top bar has a search
  toggle (⌘F, or /: ActivitySearch, words and a date range, at the top of the column; Esc closes) and
  a calendar (⌘G: days with Activity are dotted; a day loaded is scrolled to, else the feed restarts
  at that day, `anchor`, and a "Today" pill brings it back). The pills ("Today", "N new") share the
  Journal's rail in the gutter beside the column (`PageRail`). The Module chips and Filters are
  one quiet row at the top of the column.
  States: Skeleton rows while loading, "Nothing matches · Clear filters", a first-open explainer card (the first line of the list, so it scrolls away).
-->
<script lang="ts">
  import { createInfiniteQuery, createQuery, useQueryClient } from '@tanstack/svelte-query';
  import ArrowUp from '~icons/lucide/arrow-up';
  import History from '~icons/lucide/history';
  import CalendarDays from '~icons/lucide/calendar-days';
  import Search from '~icons/lucide/search';
  import SlidersHorizontal from '~icons/lucide/sliders-horizontal';
  import { onDestroy, untrack } from 'svelte';
  import ActivityRow from '../../lib/activity/ActivityRow.svelte';
  import { activityFocus } from '../../lib/activity/focus.svelte';
  import ItemHistoryPanel from '../../lib/activity/ItemHistoryPanel.svelte';
  import { optionsQuery } from '../../lib/activity/queries';
  import { type ItemRef, type ActivityRowView, commands } from '../../lib/ipc/bindings';
  import { unwrap } from '../../lib/ipc/unwrap';
  import { enteringList } from '../../lib/enter-list';
  import { isPlainArrow } from '../../lib/row-keys';
  import { hasMod, shortcutLabel } from '../../lib/platform';
  import { usePageSlot } from '../../lib/router';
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
  import PageRail from '../../lib/ui/PageRail.svelte';
  import Pill from '../../lib/ui/Pill.svelte';
  import Skeleton from '../../lib/ui/Skeleton.svelte';
  import VirtualList from '../../lib/ui/VirtualList.svelte';
  import { viewport } from '../../lib/viewport.svelte';
  import { landingRow, walkRows } from './row-walk';
  import { routeForLink } from '../../shell/deep-links';
  import { moduleContext } from '../../shell/module-context';
  import { modules } from '../../shell/registry';
  import { useResolveConflict } from '../../shell/resolve-conflict.svelte';
  import ActivityCalendar from './ActivityCalendar.svelte';
  import ActivitySearch from './ActivitySearch.svelte';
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
  import { activityLauncher } from './launcher.svelte';
  import { openPathOf } from './open';
  import { activityHeadQuery, activityListQuery } from './queries';
  import {
    dataWithChangedRows,
    dayIndex,
    estimate,
    itemsOf,
    localDate,
    mergeDays,
    newerThan,
    removesRows,
    sameRows,
    TOP_PX,
    type TimelineItem,
    withAnchor,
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
    anchor = null; // another question starts from the newest rows again
    const text = serialize(next);
    // What was typed in the search field is not kept, so a typing pause is not a change to save.
    if (text === saved) return;
    saved = text;
    void commands.settingsSave([{ key: FILTERS_KEY, value: text }]);
  }

  // A day picked in the calendar that is not loaded: the feed restarts at that day.
  let anchor = $state<string | null>(null);
  const baseQuery = $derived(toQuery(filters, options.data?.kinds ?? []));
  const query = $derived(withAnchor(baseQuery, anchor));
  const enabled = $derived(ready && options.isSuccess);
  const list = createInfiniteQuery(() => ({ ...activityListQuery(query), enabled }));
  const head = createQuery(() => ({ ...activityHeadQuery(query), enabled }));

  const days = $derived(mergeDays(list.data?.pages ?? []));
  let opened = $state<Set<string>>(new Set());
  // The first-open explainer, dismissed for good on this device. It is the list's first line.
  const explainer = $derived(settings.isSuccess && settings.data.values[EXPLAINER_KEY] !== true);
  const items = $derived(itemsOf(days, opened, explainer, list.hasNextPage));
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
      // Only the very top follows the new rows; a list a little way down (inside the "away"
      // margin) keeps its row under the finger while rows slip in above it.
      if (viewTop <= 0 || removed) listRef?.releaseAnchor();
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
    viewTop = offset;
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
    anchor = null;
    picked = null;
    pickedKey = null;
  });

  let phone = $state({ sheet: false });

  // Search: the top bar toggle, ⌘F and `/`. Closing drops the words and the range.
  let searching = $state(false);
  let searchRef = $state<ReturnType<typeof ActivitySearch> | null>(null);
  function closeSearch() {
    searching = false;
    if (filters.words !== '' || filters.range !== null) change({ ...filters, words: '', range: null });
  }
  function toggleSearch() {
    if (searching) closeSearch();
    else searching = true;
  }
  $effect(() => {
    if (!activityLauncher.search) return;
    activityLauncher.search = false;
    if (untrack(() => searching)) searchRef?.focus();
    else searching = true;
  });

  // Dates: the top bar calendar (⌘G) and the Today pill.
  let calendarOpen = $state(false);
  let calendarAnchor = $state<HTMLButtonElement | null>(null);
  let flashDay = $state<string | null>(null);
  let flashAfterLoad: string | null = null;
  let flashTimer: ReturnType<typeof setTimeout> | undefined;
  function flash(date: string) {
    clearTimeout(flashTimer);
    flashDay = date;
    flashTimer = setTimeout(() => (flashDay = null), 1400);
  }
  onDestroy(() => clearTimeout(flashTimer));

  /** The day at the top of the view, for the calendar to open on: the nearest heading above it. */
  let viewTop = $state(0);
  const dayInView = $derived.by(() => {
    void viewTop;
    const at = listRef ? listRef.indexAt(viewTop + 1) : 0;
    for (let i = Math.min(at, items.length - 1); i >= 0; i -= 1) {
      const item = items[i];
      if (item?.kind === 'day') return item.date;
    }
    return today;
  });

  function openCalendar() {
    calendarOpen = !calendarOpen;
  }
  const slot = usePageSlot();
  /** Scrolls to a day with Activity: where it is loaded, else the feed restarts at it. */
  function jumpTo(date: string) {
    const r = filters.range;
    // A day outside the date range would show nothing: the range steps aside.
    if (r && (date < r.from || date > r.to)) filters = { ...filters, range: null };
    const at = dayIndex(items, date);
    if (at >= 0 && filters.range === r) {
      slot.landed();
      listRef?.scrollToIndex(at);
      flash(date);
      return;
    }
    if (date === today) {
      goToToday();
      return;
    }
    flashAfterLoad = date;
    anchor = date;
  }
  // The feed that restarted at a day is in: flash that day's heading.
  $effect(() => {
    if (flashAfterLoad === null || !enabled || list.isPending || total === 0) return;
    const date = flashAfterLoad;
    flashAfterLoad = null;
    flash(date);
  });
  /** Back to the newest rows, at the top. */
  function goToToday() {
    if (anchor !== null) anchor = null;
    else listRef?.scrollToOffset(0, true);
  }

  const ROW = '[data-activity-row], [data-activity-burst]';

  /**
   * Gives the row (or burst) with this key the focus. The list draws only the rows near the view,
   * so it is scrolled there first and the row is waited for; once it is real it is scrolled in again
   * with its true height, clear of the pinned day heading.
   */
  async function focusRow(key: string) {
    const index = items.findIndex((item) => item.key === key);
    if (index < 0) return;
    listRef?.reveal(index);
    let el: HTMLElement | null = null;
    for (let i = 0; i < 30 && !el; i++) {
      await new Promise((resolve) => requestAnimationFrame(resolve));
      el = [...document.querySelectorAll<HTMLElement>(ROW)].find(
        (r) => (r.dataset.activityRow ?? r.dataset.activityBurst) === key,
      ) ?? null;
    }
    el?.focus({ preventScroll: true });
    listRef?.reveal(items.findIndex((item) => item.key === key));
  }

  /** ↑ ↓ walk between rows; with nothing focused they land on the newest row. */
  function walkKeys(e: KeyboardEvent): boolean {
    if (!slot.active) return false;
    if (enteringList(e)) {
      const key = landingRow(items);
      if (key === null) return false;
      void focusRow(key);
      return true;
    }
    const dir = isPlainArrow(e);
    const el = e.target instanceof HTMLElement && e.target.matches(ROW) ? e.target : null;
    if (!dir || !el || e.defaultPrevented) return false;
    const step = walkRows(items, el.dataset.activityRow ?? el.dataset.activityBurst ?? null, dir);
    if (!step || !('key' in step)) return false;
    void focusRow(step.key);
    return true;
  }

  function onkeydown(e: KeyboardEvent) {
    if (walkKeys(e)) {
      e.preventDefault();
      return;
    }
    if (!hasMod(e) || e.shiftKey) return;
    if (e.code === 'KeyG' || e.key === 'g') {
      e.preventDefault();
      openCalendar();
    } else if (e.code === 'KeyF' || e.key === 'f') {
      e.preventDefault(); // not the browser's find
      if (searching) searchRef?.focus();
      else searching = true;
    }
  }
</script>

{#snippet dayHeading(date: string, count: number, more: boolean)}
  <DayHeading {date} {today} summary={more ? `${count}+ changes` : countLabel(count, 'change')} flash={flashDay === date} />
{/snippet}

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

<svelte:window {onkeydown} />

{#snippet headerActions()}
  <IconButton
    icon={Search}
    label="Search Activity"
    shortcut={viewport.isPhone ? undefined : shortcutLabel('F')}
    aria-pressed={searching}
    onclick={toggleSearch}
  />
  <IconButton
    bind:ref={calendarAnchor}
    icon={CalendarDays}
    label="Go to date"
    shortcut={viewport.isPhone ? undefined : shortcutLabel('G')}
    aria-haspopup="dialog"
    aria-expanded={calendarOpen}
    onclick={openCalendar}
  />
  {#if viewport.isPhone}
    <IconButton
      icon={SlidersHorizontal}
      label="Filters"
      onclick={() => (phone.sheet = true)}
    />
  {/if}
{/snippet}

<div class="flex h-full min-h-0 selectable" data-activity>
  <div class="flex min-h-0 min-w-0 flex-1 flex-col">
    <!-- Phone shows a large title here; on desktop PageHeader renders nothing and the box collapses. -->
    <div class="shrink-0 px-(--pad) pt-(--pad) empty:hidden">
      <PageHeader title="Activity" icon={History} hue="--hue-settings" actions={headerActions} moduleActions />
    </div>

    <!-- The search view and the filter row stay in the centred column; the list below scrolls at full
      width (the scrollbar sits at the window edge) with its own column inside. -->
    <div class="flex min-h-0 flex-1 flex-col">
      <div class="shrink-0 overflow-y-hidden px-(--pad) pb-2 [scrollbar-gutter:stable] desktop:pt-(--page-top)">
        <div class="page-column flex flex-col gap-2.5">
          {#if searching}
            <ActivitySearch
              bind:this={searchRef}
              words={filters.words}
              range={filters.range}
              {today}
              weekStart={core.weekStart}
              onwords={(words) => change({ ...filters, words })}
              onrange={(range) => change({ ...filters, range })}
              onclose={closeSearch}
            />
          {/if}
          <FilterBar {filters} options={options.data} {today} onchange={change} bind:phone />
        </div>
      </div>

      <div class="relative min-h-0 flex-1">
        {#if list.isError}
          <div class="page-column px-(--pad)"><ErrorBanner error={list.error} onretry={() => list.refetch()} /></div>
        {:else if !enabled || list.isPending}
          <div class="page-column flex flex-col gap-3 px-(--pad) pt-2" data-activity-loading>
            {#each [0, 1, 2, 3, 4, 5] as n (n)}
              <div class="grid gap-2 desktop:grid-cols-[4rem_1fr] desktop:gap-x-3.5">
                <Skeleton class="hidden h-3 w-10 desktop:block" />
                <div class="flex flex-col gap-2">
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
                onclick={() => change(clearFilters({ ...filters, range: null, words: '' }))}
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
            scrollKey="activity"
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
                {@render dayHeading(item.date, item.count, item.more)}
              {/if}
            {/snippet}
            {#snippet row(item)}
              {#if item.kind === 'explainer'}
                {@render explainerCard()}
              {:else if item.kind === 'day'}
                {@render dayHeading(item.date, item.count, item.more)}
              {:else if item.kind === 'burst'}
                <BurstRow
                  itemKey={item.key}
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
          {#if away || anchor !== null}
            <!-- Every floating pill, in the right corner: in the gutter beside the column when the
              window is wide enough, else inside the column's right edge (PageRail). The overlay
              never takes clicks. "N new" takes the place of "Today": both go to the top. -->
            <PageRail pageWidth={core.pageWidth}>
                  <!-- Below the pinned day heading, so the pill never hides the date; on a phone (where the heading
                    can wrap to two lines) at the bottom of the rail, like the Journal's phone pills. -->
                  <div class="mt-14 phone:mt-auto phone:mb-8 flex flex-col items-[inherit] gap-2">
                    {#if fresh > 0 && away && anchor === null}
                      <Pill icon={ArrowUp} class="pointer-events-auto" onclick={showNew}>
                        {fresh >= 50 ? '50+' : fresh} new
                      </Pill>
                    {:else}
                      <Pill icon={ArrowUp} class="pointer-events-auto" onclick={goToToday}>Today</Pill>
                    {/if}
                  </div>
            </PageRail>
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
<ActivityCalendar
  bind:open={calendarOpen}
  anchor={calendarAnchor}
  {today}
  weekStart={core.weekStart}
  highlight={dayInView}
  query={baseQuery}
  onshow={jumpTo}
/>
