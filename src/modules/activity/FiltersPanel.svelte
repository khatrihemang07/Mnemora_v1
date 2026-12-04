<!--
  FiltersPanel: what the Filters button opens (a Popover on a desktop, a Sheet on a phone): Kinds
  grouped by Module, Devices and Sources, each a tick list. Kinds that are hidden by default
  (reordered, settings) are there, unticked, with "hidden by default". With no device or source
  ticked every one shows. `modules` and `dates` add the Module chips and the date choices for the
  phone, which has no bar of its own for them. Clear puts the Module, kinds, devices and sources back
  as they come.
-->
<script lang="ts">
  import Check from '~icons/lucide/check';
  import { hueOf, moduleLabel } from '../../lib/activity/rows';
  import type { ActivityOptions } from '../../lib/ipc/bindings';
  import Button from '../../lib/ui/Button.svelte';
  import type { WeekStart } from '../../lib/ui/calendar';
  import FilterChips from '../../lib/ui/FilterChips.svelte';
  import DatePanel from './DatePanel.svelte';
  import {
    type ActivityFilters,
    activeCount,
    canClear,
    clearFilters,
    kindOn,
    MODULE_ALL,
    setKind,
    toggled,
  } from './filters';

  interface Props {
    filters: ActivityFilters;
    options: ActivityOptions;
    onchange: (next: ActivityFilters) => void;
    /** Show the Module chips and the date choices too (the phone sheet). */
    full?: boolean;
    today: string;
    weekStart: WeekStart;
    /** The sheet's Done button. */
    ondone?: () => void;
  }
  let { filters, options, onchange, full = false, today, weekStart, ondone }: Props = $props();

  const groups = $derived(
    options.modules
      .filter((m) => filters.module === MODULE_ALL || filters.module === m)
      .map((module) => ({ module, kinds: options.kinds.filter((k) => k.module === module) }))
      .filter((g) => g.kinds.length > 0),
  );
  const chips = $derived([
    { value: MODULE_ALL, label: 'All' },
    ...options.modules.map((m) => ({ value: m, label: moduleLabel(m) })),
  ]);
</script>

<div class="flex min-w-64 flex-col gap-3 text-sm" data-filters-panel>
  {#if full}
    <section>
      <h3 class="mb-1.5 text-2xs font-semibold tracking-wide text-faint uppercase">Module</h3>
      <FilterChips
        label="Module"
        hue="--hue-settings"
        options={chips}
        value={filters.module}
        onchange={(module) => onchange({ ...filters, module })}
      />
    </section>
  {/if}

  <section>
    <h3 class="mb-1 text-2xs font-semibold tracking-wide text-faint uppercase">Kinds</h3>
    {#each groups as group (group.module)}
      <div class="mb-1" style="--h: var({hueOf(group.module)})">
        <p class="flex items-center gap-1.5 px-1 py-1 text-xs font-semibold text-(--h)">
          {moduleLabel(group.module)}
        </p>
        {#each group.kinds as k (k.kind)}
          {@render tick(
            kindOn(filters, k),
            k.label,
            k.hidden ? 'hidden by default' : '',
            () => onchange(setKind(filters, k, !kindOn(filters, k))),
          )}
        {/each}
      </div>
    {/each}
  </section>

  <section>
    <h3 class="mb-1 text-2xs font-semibold tracking-wide text-faint uppercase">Device</h3>
    {#each options.devices as d (d.id)}
      {@render tick(
        filters.devices.includes(d.id),
        d.name,
        d.this_device ? 'this device' : '',
        () => onchange({ ...filters, devices: toggled(filters.devices, d.id) }),
      )}
    {/each}
  </section>

  <section>
    <h3 class="mb-1 text-2xs font-semibold tracking-wide text-faint uppercase">Source</h3>
    {#each options.sources as s (s.id)}
      {@render tick(
        filters.sources.includes(s.id),
        s.label,
        '',
        () => onchange({ ...filters, sources: toggled(filters.sources, s.id) }),
      )}
    {/each}
    <p class="px-1 pt-1 text-xs text-faint">
      Tick to show only those; with none ticked every device and source shows.
    </p>
  </section>

  {#if full}
    <section>
      <h3 class="mb-1.5 text-2xs font-semibold tracking-wide text-faint uppercase">Date</h3>
      <DatePanel
        value={filters.range}
        {today}
        {weekStart}
        onpick={(range) => onchange({ ...filters, range })}
      />
    </section>
  {/if}

  <div class="sticky bottom-0 flex items-center justify-between gap-2 bg-pop pt-1">
    {#if canClear(filters)}
      <Button variant="ghost" size="sm" onclick={() => onchange(clearFilters(filters))}>
        Clear{#if activeCount(filters) > 0} ({activeCount(filters)}){/if}
      </Button>
    {:else}
      <span></span>
    {/if}
    {#if ondone}<Button variant="primary" size="sm" onclick={ondone}>Done</Button>{/if}
  </div>
</div>

{#snippet tick(on: boolean, label: string, note: string, toggle: () => void)}
  <button
    type="button"
    role="checkbox"
    aria-checked={on}
    class="flex w-full cursor-pointer items-center gap-2 rounded-sm px-1 py-1 text-left hover:bg-hover phone:py-2"
    onclick={toggle}
  >
    <span
      class="grid size-4 shrink-0 place-items-center rounded-xs border {on
        ? 'border-transparent bg-accent text-on-accent'
        : 'border-line-strong bg-surface'}"
    >
      {#if on}<Check class="size-3" />{/if}
    </span>
    <span class="min-w-0 flex-1 truncate text-ink">{label}</span>
    {#if note}<span class="shrink-0 text-xs text-faint">{note}</span>{/if}
  </button>
{/snippet}
