<!--
  FilterBar: how the person narrows Activity. Desktop: the Module chips (All · Journal · Todo · …), a
  Filters chip with a count badge that opens a Popover of kinds, devices and sources (a Clear link
  beside it while a Module or kind is narrowed), then at the right a search field (it shrinks first, down to a short field, so the bar keeps to one line beside the History panel) and an "Any date ▾" chip.
  Phone: no bar, only a summary line of what is narrowing the page with Clear, and the search field
  when the header's search button is on; the header's filter button opens the same panel in a Sheet,
  with the Module chips and the dates inside it. `phone` is shared with the page's header buttons.
-->
<script lang="ts">
  import { untrack } from 'svelte';
  import Calendar from '~icons/lucide/calendar';
  import Search from '~icons/lucide/search';
  import SlidersHorizontal from '~icons/lucide/sliders-horizontal';
  import X from '~icons/lucide/x';
  import { DOT, moduleLabel } from '../../lib/activity/rows';
  import type { ActivityOptions } from '../../lib/ipc/bindings';
  import { SEARCH_DEBOUNCE_MS } from '../../lib/timing';
  import Button from '../../lib/ui/Button.svelte';
  import type { WeekStart } from '../../lib/ui/calendar';
  import Chip from '../../lib/ui/Chip.svelte';
  import FilterChips from '../../lib/ui/FilterChips.svelte';
  import IconButton from '../../lib/ui/IconButton.svelte';
  import Input from '../../lib/ui/Input.svelte';
  import Popover from '../../lib/ui/Popover.svelte';
  import Sheet from '../../lib/ui/Sheet.svelte';
  import { viewport } from '../../lib/viewport.svelte';
  import DatePanel from './DatePanel.svelte';
  import FiltersPanel from './FiltersPanel.svelte';
  import {
    type ActivityFilters,
    activeCount,
    canClear,
    clearFilters,
    MODULE_ALL,
    rangeLabel,
    summaryParts,
  } from './filters';

  interface Props {
    filters: ActivityFilters;
    options: ActivityOptions | undefined;
    today: string;
    weekStart: WeekStart;
    onchange: (next: ActivityFilters) => void;
    /** Phone state the header's buttons set: the search field shown, the Filters sheet open. Bound, as the sheet closes itself. */
    phone: { search: boolean; sheet: boolean };
  }
  let { filters, options, today, weekStart, onchange, phone = $bindable() }: Props = $props();

  let filtersOpen = $state(false);
  let filtersAnchor = $state<HTMLButtonElement | null>(null);
  let dateOpen = $state(false);
  let dateAnchor = $state<HTMLButtonElement | null>(null);
  let searchField = $state<HTMLInputElement | null>(null);

  // What is typed reaches the filters once typing pauses; Clear (or anything else that empties the
  // filters' words) empties the field.
  let typed = $state(untrack(() => filters.words));
  $effect(() => {
    const words = typed;
    if (words === untrack(() => filters.words)) return;
    const timer = setTimeout(
      () => onchange({ ...untrack(() => filters), words }),
      SEARCH_DEBOUNCE_MS,
    );
    return () => clearTimeout(timer);
  });
  $effect(() => {
    const words = filters.words;
    untrack(() => {
      if (words !== typed) typed = words;
    });
  });
  $effect(() => {
    if (viewport.isPhone && phone.search) searchField?.focus();
  });

  const chips = $derived([
    { value: MODULE_ALL, label: 'All' },
    ...(options?.modules ?? []).map((m) => ({ value: m, label: moduleLabel(m) })),
  ]);
  const count = $derived(activeCount(filters));
  const summary = $derived(summaryParts(filters, options).join(' · '));
  const dateOn = $derived(filters.range !== 'any');
</script>

{#snippet search()}
  <div class="relative min-w-0 flex-1 desktop:ml-auto desktop:max-w-56 desktop:min-w-24">
    <Search class="pointer-events-none absolute top-1/2 left-2.5 size-4 -translate-y-1/2 text-faint" />
    <Input
      bind:ref={searchField}
      bind:value={typed}
      label="Search Activity"
      placeholder="Search Activity"
      type="search"
      ownClear
      class="pl-8 {typed ? 'pr-8' : ''}"
    />
    {#if typed}
      <IconButton
        icon={X}
        label="Clear search"
        size="xs"
        variant="quiet"
        class="absolute top-1/2 right-1.5 -translate-y-1/2"
        onclick={() => {
          typed = '';
          onchange({ ...filters, words: '' });
        }}
      />
    {/if}
  </div>
{/snippet}

{#if viewport.isPhone}
  <div class="flex flex-col gap-2" data-filter-bar>
    {#if phone.search || typed}<div class="flex">{@render search()}</div>{/if}
    {#if summary || dateOn}
      <div class="flex items-center justify-between gap-2 text-xs text-muted" data-filter-summary>
        <span class="min-w-0 truncate">
          {summary}{#if summary && dateOn}{DOT}{/if}{#if dateOn}{rangeLabel(filters.range, today)}{/if}
        </span>
        {#if canClear(filters)}
          <button
            type="button"
            class="shrink-0 cursor-pointer rounded-sm font-semibold text-ink hover:underline"
            onclick={() => onchange(clearFilters(filters))}
          >
            Clear
          </button>
        {/if}
      </div>
    {/if}
  </div>
  {#if options}
    <Sheet open={phone.sheet} title="Filters" onclose={() => (phone.sheet = false)}>
      <FiltersPanel
        full
        {filters}
        {options}
        {onchange}
        {today}
        {weekStart}
        ondone={() => (phone.sheet = false)}
      />
    </Sheet>
  {/if}
{:else}
  <div class="flex flex-wrap items-center gap-2" data-filter-bar>
    <FilterChips
      label="Module"
      hue="--hue-settings"
      options={chips}
      value={filters.module}
      class="shrink-0"
      onchange={(module) => onchange({ ...filters, module })}
    />
    <Chip
      bind:ref={filtersAnchor}
      icon={SlidersHorizontal}
      tone={count > 0 ? 'warm' : 'plain'}
      hue="--hue-settings"
      aria-expanded={filtersOpen}
      disabled={!options}
      onclick={() => (filtersOpen = !filtersOpen)}
    >
      Filters
      {#if count > 0}
        <span
          class="grid min-w-4 place-items-center rounded-full bg-ink px-1 text-2xs leading-4 text-bg"
          data-filter-count>{count}</span
        >
      {/if}
    </Chip>
    {#if filters.item}
      <Chip
        icon={X}
        tone="warm"
        hue="--hue-settings"
        chevron={false}
        title="Show everything again"
        onclick={() => onchange({ ...filters, item: null, itemTitle: '' })}
        data-item-chip
      >
        <span class="max-w-32 truncate">Only {filters.itemTitle || 'this item'}</span>
      </Chip>
    {/if}
    <!-- The item chip takes its own filter off, so Clear is for the rest: the bar keeps to one line. -->
    {#if canClear({ ...filters, item: null })}
      <Button variant="ghost" size="sm" onclick={() => onchange(clearFilters(filters))}>Clear</Button>
    {/if}
    {@render search()}
    <Chip
      bind:ref={dateAnchor}
      icon={Calendar}
      tone={dateOn ? 'warm' : 'plain'}
      hue="--hue-settings"
      aria-expanded={dateOpen}
      onclick={() => (dateOpen = !dateOpen)}
    >
      {rangeLabel(filters.range, today)}
    </Chip>
  </div>
  {#if options}
    <Popover bind:open={filtersOpen} anchor={filtersAnchor} label="Filters" capHeight>
      <div class="min-h-0 w-72 overflow-y-auto">
        <FiltersPanel {filters} {options} {onchange} {today} {weekStart} />
      </div>
    </Popover>
  {/if}
  <Popover bind:open={dateOpen} anchor={dateAnchor} label="Date" align="end">
    <DatePanel
      value={filters.range}
      {today}
      {weekStart}
      onpick={(range) => {
        onchange({ ...filters, range });
        dateOpen = false;
      }}
    />
  </Popover>
{/if}
