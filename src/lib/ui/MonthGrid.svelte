<!--
  MonthGrid: the twelve months of one year for picking a month, with ‹ › to change the year. `year`
  is bindable. Months are `YYYY-MM-01` dates: `selected` is filled, `marked` months get a dot and
  `hollow` ones a ring, `disabled` greys one out, `minYear`/`maxYear` stop the ‹ › and the current month wears a ring. `hue` is a Module
  hue token name for the ring and dots; the brand accent by default.
-->
<script lang="ts">
  import ChevronLeft from '~icons/lucide/chevron-left';
  import ChevronRight from '~icons/lucide/chevron-right';
  import IconButton from './IconButton.svelte';

  interface Props {
    year: number;
    /** The month shown as picked, `YYYY-MM-01`. */
    selected?: string | null;
    /** The current month, `YYYY-MM-01`. */
    current: string;
    marked?: ReadonlySet<string>;
    hollow?: ReadonlySet<string>;
    markedLabel?: string;
    hollowLabel?: string;
    disabled?: (month: string) => boolean;
    /** The first and last year the ‹ › reach; an arrow that would leave them is disabled. */
    minYear?: number | null;
    maxYear?: number | null;
    hue?: string;
    onpick: (month: string) => void;
    class?: string;
  }
  let {
    year = $bindable(),
    selected = null,
    current,
    marked,
    hollow,
    markedLabel = '',
    hollowLabel = '',
    disabled,
    minYear = null,
    maxYear = null,
    hue,
    onpick,
    class: cls = '',
  }: Props = $props();

  const NAMES = Array.from({ length: 12 }, (_, i) =>
    new Intl.DateTimeFormat('en-GB', { month: 'long', timeZone: 'UTC' }).format(
      new Date(Date.UTC(2000, i, 1)),
    ),
  );
  const monthAt = (i: number) => `${String(year).padStart(4, '0')}-${String(i + 1).padStart(2, '0')}-01`;
</script>

<div class="select-none {cls}" style={hue ? `--cal-hue: var(${hue})` : undefined}>
  <div class="mb-2 flex items-center gap-1">
    <span
      class="flex-1 px-1.5 py-1 font-content text-base leading-normal text-ink"
      style="font-weight: var(--display-weight)"
      aria-live="polite">{year}</span
    >
    <IconButton
      icon={ChevronLeft}
      label="Previous year"
      size="sm"
      class="phone:relative phone:before:absolute phone:before:-inset-2 phone:before:content-['']"
      disabled={minYear !== null && year - 1 < minYear}
      onclick={() => (year -= 1)}
    />
    <IconButton
      icon={ChevronRight}
      label="Next year"
      size="sm"
      class="phone:relative phone:before:absolute phone:before:-inset-2 phone:before:content-['']"
      disabled={maxYear !== null && year + 1 > maxYear}
      onclick={() => (year += 1)}
    />
  </div>
  <div class="grid grid-cols-3 gap-1.5">
    {#each NAMES as name, i (name)}
      {@const month = monthAt(i)}
      {@const off = disabled?.(month) ?? false}
      <button
        type="button"
        aria-label="{name} {year}{marked?.has(month) && markedLabel ? `, ${markedLabel}` : hollow?.has(month) && hollowLabel ? `, ${hollowLabel}` : ''}"
        aria-current={month === current ? 'date' : undefined}
        aria-pressed={selected === month}
        aria-disabled={off || undefined}
        class="relative h-10 rounded-sm text-sm text-ink transition-colors duration-(--dur) ease-out
          {off ? 'cursor-default opacity-35' : 'cursor-pointer hover:bg-hover'}
          {selected === month ? 'bg-active font-semibold' : ''}
          {month === current ? 'shadow-[inset_0_0_0_1.5px_var(--cal-hue,var(--accent))]' : ''}"
        onclick={() => !off && onpick(month)}
      >
        {name.slice(0, 3)}
        {#if marked?.has(month)}
          <span
            aria-hidden="true"
            class="absolute bottom-1 left-1/2 -ml-0.5 size-1 rounded-full bg-(--cal-hue,var(--accent))"
          ></span>
        {:else if hollow?.has(month)}
          <span
            aria-hidden="true"
            class="absolute bottom-0.75 left-1/2 -ml-0.75 size-1.5 rounded-full border border-(--cal-hue,var(--accent))"
          ></span>
        {/if}
      </button>
    {/each}
  </div>
</div>
