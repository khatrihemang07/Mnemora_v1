<!--
  DatePanel: the date filter's choices: Any date, Today, Yesterday, Last 7 days, Last 30 days, and a
  month Calendar to pick one day (dots mark nothing here; every day can be asked for). Drawn inside
  the "Any date" popover on a desktop and inside the Filters sheet on a phone.
-->
<script lang="ts">
  import { untrack } from 'svelte';
  import Calendar from '../../lib/ui/Calendar.svelte';
  import type { WeekStart } from '../../lib/ui/calendar';
  import { rangeLabel } from './filters';

  interface Props {
    /** A preset or one day, as in the filters. */
    value: string;
    today: string;
    weekStart: WeekStart;
    onpick: (range: string) => void;
  }
  let { value, today, weekStart, onpick }: Props = $props();

  const PRESETS = ['any', 'today', 'yesterday', '7', '30'];
  let month = $state(untrack(() => (/^\d{4}-\d{2}-\d{2}$/.test(value) ? value : today).slice(0, 7)));
</script>

<div class="flex flex-col gap-3" data-date-panel>
  <div class="flex flex-wrap gap-1.5" role="radiogroup" aria-label="Date">
    {#each PRESETS as preset (preset)}
      {@const on = value === preset}
      <button
        type="button"
        role="radio"
        aria-checked={on}
        class="cursor-pointer rounded-full border px-2.5 py-1 text-xs font-semibold whitespace-nowrap select-none transition-[transform,background-color,border-color] duration-(--dur) ease-out active:scale-[0.96]
          {on
          ? 'border-transparent bg-[color-mix(in_oklch,var(--hue-settings)_18%,transparent)] text-ink'
          : 'border-line-strong bg-surface-2 text-ink hover:border-faint'}"
        onclick={() => onpick(preset)}
      >
        {rangeLabel(preset, today)}
      </button>
    {/each}
  </div>
  <Calendar
    bind:month
    {today}
    {weekStart}
    selected={/^\d{4}-\d{2}-\d{2}$/.test(value) ? value : null}
    hue="--hue-settings"
    showToday
    onpick={(day) => onpick(day)}
  />
</div>
