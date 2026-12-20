<!--
  BurstRow: several changes to one item within ten minutes, folded into one row ("3 changes ·
  Priority, Due date, Moved") that unfolds under itself. Laid out like ActivityRow: the newest time in
  the 4rem left column on a desktop (the span in its tooltip), and above the text on a phone, small, as
  the Journal's Entry does (there the span, since no tooltip shows), a small icon before the title. The tags are the first row's Module and, when
  some change came from another device, that device; a Conflict inside is flagged.
-->
<script lang="ts">
  import ChevronRight from '~icons/lucide/chevron-right';
  import { BurstIcon } from '../../lib/activity/kind-icons';
  import { DOT, hueOf, isConflict, moduleLabel, timeText } from '../../lib/activity/rows';
  import type { ActivityRowView } from '../../lib/ipc/bindings';
  import type { TimeFormat } from '../../lib/time/format';
  import { rowStops } from '../../lib/row-stops';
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
    /** The row's key in the list, for the keys that walk between rows. */
    itemKey: string;
  }
  let { rows, open, timeFormat, oneModule, ontoggle, divided, itemKey }: Props = $props();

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
  data-activity-burst={itemKey}
  {@attach rowStops({ group: 'activity' })}
  {divided}
  class="grid w-[calc(100%+1.25rem)] cursor-pointer gap-0.5 text-left desktop:grid-cols-[4rem_1fr] desktop:gap-x-3.5
    {conflict ? 'bg-[color-mix(in_oklch,var(--warning)_14%,transparent)]' : ''}"
  style="--h: var({hueOf(newest.item.module)})"
  onclick={ontoggle}
>
  <time class="text-xs text-faint tabular-nums desktop:pt-[3px]" title={span}>
    <span class="desktop:hidden">{span}</span><span class="hidden desktop:inline">{timeText(newest.at, timeFormat)}</span>
  </time>
  <div class="min-w-0">
    <div class="flex items-center gap-1.5">
      <BurstIcon class="size-3.5 shrink-0 text-(--h)" />
      <span
        class="min-w-0 flex-1 truncate font-content font-(weight:--display-weight) text-ink {deleted ? 'line-through decoration-faint' : ''}"
      >
        {newest.title}
      </span>
      <ChevronRight
        class="size-4 shrink-0 text-faint transition-transform duration-(--dur) {open ? 'rotate-90' : ''}"
      />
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
</ListRow>
