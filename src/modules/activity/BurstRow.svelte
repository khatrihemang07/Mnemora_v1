<!--
  BurstRow: several changes to one item within ten minutes, folded into one row ("3 changes ·
  Priority, Due date, Moved") that unfolds under itself. The tags are the first row's Module and, when
  some change came from another device, that device; a Conflict inside is flagged.
-->
<script lang="ts">
  import ChevronRight from '~icons/lucide/chevron-right';
  import { BurstIcon } from '../../lib/activity/kind-icons';
  import { DOT, hueOf, isConflict, moduleLabel, timeText } from '../../lib/activity/rows';
  import type { ActivityRowView } from '../../lib/ipc/bindings';
  import type { TimeFormat } from '../../lib/time/format';
  import ListRow from '../../lib/ui/ListRow.svelte';

  interface Props {
    /** Newest first. */
    rows: ActivityRowView[];
    open: boolean;
    timeFormat: TimeFormat;
    oneModule: boolean;
    ontoggle: () => void;
    /** A hairline above the row (see ListRow). */
    divided?: boolean;
  }
  let { rows, open, timeFormat, oneModule, ontoggle, divided }: Props = $props();

  const newest = $derived(rows[0] as ActivityRowView);
  const oldest = $derived(rows[rows.length - 1] as ActivityRowView);
  const labels = $derived([...new Set(rows.map((r) => r.label))].join(', '));
  const others = $derived([...new Set(rows.filter((r) => !r.this_device).map((r) => r.device))]);
  const conflict = $derived(rows.some(isConflict));
  const deleted = $derived(newest.status === 'deleted');
  const span = $derived(
    oldest.at === newest.at
      ? timeText(newest.at, timeFormat)
      : `${timeText(oldest.at, timeFormat)}–${timeText(newest.at, timeFormat)}`,
  );
</script>

<ListRow
  as="button"
  type="button"
  aria-expanded={open}
  data-activity-burst
  {divided}
  class="flex w-full cursor-pointer items-start gap-3 text-left
    {conflict ? 'bg-[color-mix(in_oklch,var(--warning)_14%,transparent)]' : ''}"
  style="--h: var({hueOf(newest.item.module)})"
  onclick={ontoggle}
>
  <span
    class="mt-px grid size-8 shrink-0 place-items-center rounded-sm bg-[color-mix(in_oklch,var(--h)_16%,transparent)] text-(--h)"
  >
    <BurstIcon class="size-4" />
  </span>
  <div class="min-w-0 flex-1">
    <div class="flex items-baseline gap-2">
      <span
        class="min-w-0 flex-1 truncate font-content font-(weight:--display-weight) text-ink {deleted ? 'line-through decoration-faint' : ''}"
      >
        {newest.title}
      </span>
      <span class="shrink-0 text-xs text-faint tabular-nums">{span}</span>
    </div>
    <div class="font-content text-sm text-muted wrap-anywhere">
      <span class="font-medium">{rows.length} changes</span><span class="text-faint">{DOT}</span>{labels}
    </div>
    {#if !oneModule || others.length > 0 || conflict}
      <div class="mt-0.5 flex flex-wrap gap-x-1.5 text-xs text-faint">
        {#if !oneModule}<span>{moduleLabel(newest.item.module)}</span>{/if}
        {#each others as name (name)}
          {#if !oneModule}<span aria-hidden="true">·</span>{/if}
          <span>{name}</span>
        {/each}
        {#if conflict}
          {#if !oneModule || others.length > 0}<span aria-hidden="true">·</span>{/if}
          <span class="font-semibold text-warning-ink">Conflict inside</span>
        {/if}
      </div>
    {/if}
  </div>
  <ChevronRight
    class="mt-1 size-4 shrink-0 text-faint transition-transform duration-(--dur) {open ? 'rotate-90' : ''}"
  />
</ListRow>
