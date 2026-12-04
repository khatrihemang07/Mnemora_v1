<!--
  FilterBar: how the person narrows Activity, as one quiet row at the top of the column. Desktop: the
  Module chips (All · Journal · Todo · …), a Filters chip with a count badge that opens a Popover of
  kinds, devices and sources (a Clear link beside it while a Module or kind is narrowed). Search and
  dates are not here: the top bar's search toggle opens the search view (words and a date range), and
  its calendar jumps to a day. Phone: no bar, only a summary line of what is narrowing the page with
  Clear; the header's filter button opens the same panel in a Sheet, with the Module chips inside it.
  `phone` is shared with the page's header buttons.
-->
<script lang="ts">
  import SlidersHorizontal from '~icons/lucide/sliders-horizontal';
  import X from '~icons/lucide/x';
  import { DOT, moduleLabel } from '../../lib/activity/rows';
  import type { ActivityOptions } from '../../lib/ipc/bindings';
  import { rangeLabel } from '../../lib/time/search-range';
  import Button from '../../lib/ui/Button.svelte';
  import Chip from '../../lib/ui/Chip.svelte';
  import FilterChips from '../../lib/ui/FilterChips.svelte';
  import Popover from '../../lib/ui/Popover.svelte';
  import Sheet from '../../lib/ui/Sheet.svelte';
  import { viewport } from '../../lib/viewport.svelte';
  import FiltersPanel from './FiltersPanel.svelte';
  import {
    type ActivityFilters,
    activeCount,
    canClear,
    clearFilters,
    MODULE_ALL,
    summaryParts,
  } from './filters';

  interface Props {
    filters: ActivityFilters;
    options: ActivityOptions | undefined;
    today: string;
    onchange: (next: ActivityFilters) => void;
    /** Phone state the header's Filters button sets: the sheet open. Bound, as the sheet closes itself. */
    phone: { sheet: boolean };
  }
  let { filters, options, today, onchange, phone = $bindable() }: Props = $props();

  let filtersOpen = $state(false);
  let filtersAnchor = $state<HTMLButtonElement | null>(null);

  const chips = $derived([
    { value: MODULE_ALL, label: 'All' },
    ...(options?.modules ?? []).map((m) => ({ value: m, label: moduleLabel(m) })),
  ]);
  const count = $derived(activeCount(filters));
  const summary = $derived(summaryParts(filters, options).join(' · '));
  const dateOn = $derived(filters.range !== null);
</script>

{#if viewport.isPhone}
  <div class="flex flex-col gap-2" data-filter-bar>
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
  </div>
  {#if options}
    <Popover bind:open={filtersOpen} anchor={filtersAnchor} label="Filters" capHeight>
      <div class="min-h-0 w-72 overflow-y-auto">
        <FiltersPanel {filters} {options} {onchange} />
      </div>
    </Popover>
  {/if}
{/if}
