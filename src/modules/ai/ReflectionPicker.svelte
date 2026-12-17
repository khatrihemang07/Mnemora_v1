<!--
  ReflectionPicker: chooses the period the Reflections page shows. The Day kind picks days on a
  Calendar, the Week kind whole week rows, the Month kind one of twelve months with ‹ › for the year.
  A filled dot marks a kept Reflection, a ring a finished period with records and none yet, nothing
  a quiet or unfinished one (a Week marks its whole row). The ‹ › arrows stop at the month of the
  earliest record and at this month. Periods before the month of the earliest record and after the current one are greyed out. The
  footer, "Make 3 missing in December 2026", adds the finished periods that can be made to the
  Backlog (asking first when that is more than 40 requests); it is left out when there are none.
  A Popover on a desktop, a Sheet on a phone.
-->
<script lang="ts">
  import { createQuery } from '@tanstack/svelte-query';
  import type { ReflectionKind } from '../../lib/ipc/bindings';
  import { viewport } from '../../lib/viewport.svelte';
  import { clock } from '../../lib/time/clock.svelte';
  import Button from '../../lib/ui/Button.svelte';
  import Calendar from '../../lib/ui/Calendar.svelte';
  import { monthGrid } from '../../lib/ui/calendar';
  import Dialog from '../../lib/ui/Dialog.svelte';
  import MonthGrid from '../../lib/ui/MonthGrid.svelte';
  import Popover from '../../lib/ui/Popover.svelte';
  import Sheet from '../../lib/ui/Sheet.svelte';
  import { notify } from '../../lib/ui/toast';
  import { addToBacklog } from './backlog-actions';
  import { returnFocus } from './focus';
  import { datesOptions } from './queries';
  import {
    footerLabel,
    markDates,
    missingPeriods,
    periodDisabled,
    pickerMonths,
    requestEstimate,
    spanStarts,
    weekRowDays,
  } from './reflection-marks';
  import { KIND_LABEL, periodEnd, periodStartOf } from './reflection-period';
  import { BacklogFlow } from './backlog-flow.svelte';
  import { useLocalContext } from './reflections-local.svelte';

  interface Props {
    open: boolean;
    kind: ReflectionKind;
    /** The period on show: the picker opens on its month or year. */
    start: string;
    /** Where the Popover hangs (desktop). */
    anchor: HTMLElement | null;
    /** The earliest day with a record, for the back limit. */
    earliest: string | null;
    onpick: (kind: ReflectionKind, start: string) => void;
  }
  let { open = $bindable(), kind, start, anchor, earliest, onpick }: Props = $props();

  const local = useLocalContext();
  const now = $derived({
    today: local.today,
    hour: clock.now.getHours(),
    weekStart: local.weekStart,
  });

  let month = $state('1970-01');
  let year = $state(1970);
  // Each opening starts on the period on show.
  $effect(() => {
    if (!open) return;
    month = start.slice(0, 7);
    year = Number(start.slice(0, 4));
  });

  /** The days the marks and the footer need: the grid the Calendar draws, or the year and its edges. */
  const span = $derived.by((): [string, string] => {
    if (kind === 'month') return [`${year - 1}-12-25`, `${year + 1}-01-06`];
    const days = monthGrid(month, local.weekStart);
    return [days[0]?.date ?? `${month}-01`, days[41]?.date ?? `${month}-28`];
  });
  const dates = createQuery(() => ({
    ...datesOptions(span[0], span[1], local.context()),
    enabled: open,
  }));

  // Periods that are not over have no mark (they are not made yet); a Week is marked on its whole row.
  const marks = $derived.by(() => {
    if (!dates.data) return null;
    const found = markDates(kind, dates.data, now);
    return kind === 'week'
      ? { kept: weekRowDays(found.kept), can: weekRowDays(found.can) }
      : found;
  });
  const reach = $derived(pickerMonths(earliest, now));
  const anchorMonth = $derived(kind === 'month' ? `${year}-01` : month);
  const missing = $derived(
    dates.data
      ? missingPeriods(kind, spanStarts(kind, anchorMonth, local.weekStart), dates.data, now)
      : [],
  );
  const estimate = $derived(dates.data ? requestEstimate(kind, missing, dates.data, now) : 0);

  const here = $derived(periodStartOf(kind, start, local.weekStart));
  const off = (periodStart: string) => periodDisabled(kind, periodStart, earliest, now);

  function pickDay(date: string) {
    open = false;
    onpick(kind, periodStartOf(kind, date, local.weekStart));
  }

  function pickMonth(first: string) {
    open = false;
    onpick('month', first);
  }

  const flow = new BacklogFlow(
    (periods) => addToBacklog(periods, local.context()),
    (added) => {
      open = false;
      notify(`${added} added to the Backlog`);
    },
  );
  const ask = () =>
    void flow.ask(
      missing.map((periodStart) => ({ kind, start_date: periodStart })),
      estimate,
    );
</script>

{#snippet body()}
  <div class="flex w-full flex-col gap-3 desktop:w-72">
    {#if kind === 'month'}
      <MonthGrid
        bind:year
        selected={here}
        current={`${now.today.slice(0, 7)}-01`}
        marked={marks?.kept}
        hollow={marks?.can}
        markedLabel="Reflection kept"
        hollowLabel="can be made"
        disabled={off}
        minYear={Number(reach.min.slice(0, 4))}
        maxYear={Number(reach.max.slice(0, 4))}
        hue="--hue-ai"
        onpick={pickMonth}
      />
    {:else}
      <Calendar
        bind:month
        today={now.today}
        selected={kind === 'day' ? start : null}
        range={kind === 'week' ? { from: here, to: periodEnd('week', here) } : undefined}
        rows={kind === 'week'}
        marked={marks?.kept}
        hollow={marks?.can}
        markedLabel="Reflection kept"
        hollowLabel="can be made"
        weekStart={local.weekStart}
        disabled={(date) => off(periodStartOf(kind, date, local.weekStart))}
        minMonth={reach.min}
        maxMonth={reach.max}
        hue="--hue-ai"
        onpick={pickDay}
      />
    {/if}
    {#if missing.length > 0}
      <Button variant="secondary" size="sm" class="phone:h-11 phone:px-4 phone:text-sm" onclick={ask}>
        {footerLabel(kind, missing.length, anchorMonth)}
      </Button>
    {/if}
  </div>
{/snippet}

{#if viewport.isPhone}
  <Sheet
    {open}
    title="Choose a {KIND_LABEL[kind]}"
    onclose={() => (open = false)}
    restoreFocus={() => returnFocus(anchor)}
  >
    {@render body()}
  </Sheet>
{:else}
  <Popover bind:open {anchor} label="Choose a {KIND_LABEL[kind]}" align="center">
    <div class="p-1">{@render body()}</div>
  </Popover>
{/if}

<Dialog
  open={flow.confirming}
  title="Make {flow.estimate} Reflections?"
  description="This asks the Provider for about {flow.estimate} Reflections, one after another in the background, including the Days and Weeks they are made from. You can pause or clear them from the Backlog."
  overSheet={viewport.isPhone}
  onclose={() => flow.cancel()}
>
  {#snippet actions()}
    <Button variant="secondary" onclick={() => flow.cancel()}>Cancel</Button>
    <Button variant="primary" onclick={() => void flow.confirm()}>Make {flow.estimate}</Button>
  {/snippet}
</Dialog>
