<!--
  WeekGrid: a vertically scrolling month grid that runs on week after week, with no gap between
  months (the first of a month carries its short name, "Feb 1"). It starts at the week of `from`
  (today) and ends at the week of `last`; days outside that range are greyed out and cannot be
  picked. `selected` is filled, today wears a ring, `marked` days get a dot. `onmonth` reports the
  month (`YYYY-MM`) of the row at the top as it scrolls, for a label above. `reveal` is a day whose month starts at the
  top when the grid opens (the current month opens on this week, so today shows). Keyboard: arrows move by day or week, PageUp/PageDown by
  month, Home/End to the week's ends, Enter or Space picks; each day is a button in an ARIA grid.
  Date maths is in calendar.ts and week-grid.ts. `hue` is a Module hue token name for the fill.
-->
<script lang="ts">
  import { onMount, tick } from 'svelte';
  import { addDays, moveFocus, type WeekStart, weekdayLabels } from './calendar';
  import { gridWeeks, monthAtRow, revealRow, rowAtScroll } from './week-grid';

  interface Props {
    today: string;
    /** The last day that can be picked. */
    last: string;
    weekStart: WeekStart;
    selected: string | null;
    /** Days to mark with a dot. */
    marked?: ReadonlySet<string>;
    /** A day whose month starts at the top when the grid is shown (this week for the current month). */
    reveal: string;
    hue?: string;
    onpick: (date: string) => void;
    /** The month (`YYYY-MM`) of the row at the top, on mount and while scrolling. */
    onmonth: (month: string) => void;
    id?: string;
    class?: string;
  }
  let {
    today,
    last,
    weekStart,
    selected,
    marked,
    reveal,
    hue = '--hue-todo',
    onpick,
    onmonth,
    id,
    class: cls = '',
  }: Props = $props();

  /** A row is this tall (the `h-10` of a day), and this many show at once. */
  const ROW_PX = 40;
  const VISIBLE_ROWS = 5;
  const long = new Intl.DateTimeFormat('en-GB', {
    weekday: 'long',
    day: 'numeric',
    month: 'long',
    year: 'numeric',
    timeZone: 'UTC',
  });
  const short = new Intl.DateTimeFormat('en-GB', { month: 'short', timeZone: 'UTC' });

  const weeks = $derived(gridWeeks(today, last, weekStart));
  const rows = $derived(
    weeks.map((start) => ({
      start,
      days: Array.from({ length: 7 }, (_, i) => {
        const date = addDays(start, i);
        return { date, day: Number(date.slice(8)), first: date.endsWith('-01') };
      }),
    })),
  );
  const isOff = (date: string) => date < today || date > last;
  /** The last day the keyboard moved to: the one day in the tab order, until the selection moves. */
  let focusDate = $state<string | null>(null);
  const tabDate = $derived(
    focusDate && !isOff(focusDate)
      ? focusDate
      : selected && !isOff(selected)
        ? selected
        : today,
  );

  let scroller = $state<HTMLDivElement | null>(null);
  let frame = 0;

  function report() {
    frame = 0;
    if (!scroller) return;
    onmonth(monthAtRow(weeks, rowAtScroll(scroller.scrollTop, ROW_PX, weeks.length)));
  }

  function onscroll() {
    if (!frame) frame = requestAnimationFrame(report);
  }

  onMount(() => {
    if (scroller) scroller.scrollTop = revealRow(weeks, reveal) * ROW_PX;
    report();
    return () => cancelAnimationFrame(frame);
  });

  async function onkeydown(e: KeyboardEvent) {
    if (e.altKey || e.ctrlKey || e.metaKey) return;
    const moved = moveFocus(tabDate, e.key, weekStart);
    if (moved === null) return;
    e.preventDefault();
    const next = moved < today ? today : moved > last ? last : moved;
    focusDate = next;
    await tick();
    scroller?.querySelector<HTMLElement>(`[data-date="${next}"]`)?.focus();
  }
</script>

<div class="select-none {cls}" style="--cal-hue: var({hue})" {id}>
  <div role="grid" aria-label="Months">
    <div role="row" class="grid grid-cols-7 text-center">
      {#each weekdayLabels(weekStart) as label (label)}
        <div role="columnheader" class="pt-0.5 pb-1 text-2xs font-semibold text-faint">{label}</div>
      {/each}
    </div>
    <div
      bind:this={scroller}
      {onscroll}
      data-no-pager
      class="overflow-y-auto overscroll-contain"
      style="height: {ROW_PX * VISIBLE_ROWS}px"
    >
      {#each rows as row (row.start)}
        <div role="row" class="grid grid-cols-7 text-center" style="height: {ROW_PX}px">
          {#each row.days as d (d.date)}
            {@const off = isOff(d.date)}
            {@const chosen = selected === d.date}
            <div role="gridcell" aria-selected={chosen} class="grid place-items-center">
              <button
                type="button"
                data-date={d.date}
                tabindex={d.date === tabDate ? 0 : -1}
                aria-label="{long.format(new Date(`${d.date}T00:00:00Z`))}{marked?.has(d.date)
                  ? ', has Tasks'
                  : ''}"
                aria-current={d.date === today ? 'date' : undefined}
                aria-disabled={off || undefined}
                disabled={off}
                {onkeydown}
                onclick={() => onpick(d.date)}
                class="relative grid size-8 cursor-pointer place-items-center rounded-full text-sm leading-none tabular-nums transition-colors duration-(--dur) ease-out
                  disabled:cursor-default disabled:opacity-35
                  {chosen ? 'bg-(--cal-hue) font-semibold text-on-accent' : off ? 'text-faint' : 'text-ink hover:bg-hover'}
                  {d.date === today && !chosen ? 'font-semibold shadow-[inset_0_0_0_1.5px_var(--cal-hue)]' : ''}"
              >
                {#if d.first}<small class="-mb-0.5 block text-2xs font-semibold uppercase opacity-80">{short.format(new Date(`${d.date}T00:00:00Z`))}</small>{/if}
                <span>{d.day}</span>
                {#if marked?.has(d.date)}
                  <span
                    aria-hidden="true"
                    class="absolute bottom-0.5 left-1/2 -ml-0.5 size-1 rounded-full {chosen ? 'bg-on-accent' : 'bg-(--cal-hue)'}"
                  ></span>
                {/if}
              </button>
            </div>
          {/each}
        </div>
      {/each}
    </div>
  </div>
</div>
