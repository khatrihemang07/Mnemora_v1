<!--
  ActivityCalendar: Activity's go-to-date calendar (top bar button, ⌘G). A popover on desktop and a
  bottom Sheet on a phone (DatePicker). It opens on the month of the day in view; dots mark days that
  have Activity (the month shown plus its neighbours). Tapping a marked day, or Today, closes it and
  asks the feed to scroll there; tapping a day with nothing says so.
-->
<script lang="ts">
  import { createQuery } from '@tanstack/svelte-query';
  import { untrack } from 'svelte';
  import type { ActivityQuery } from '../../lib/ipc/bindings';
  import { dayText } from '../../lib/ui/when-grid';
  import type { WeekStart } from '../../lib/ui/calendar';
  import DatePicker from '../../lib/ui/DatePicker.svelte';
  import { activityDaysQuery } from './queries';

  interface Props {
    open: boolean;
    anchor: HTMLElement | null;
    today: string;
    weekStart: WeekStart;
    /** The day highlighted on opening: the day in view. */
    highlight: string;
    /** The page's question, so the dots follow the Module and device filters. */
    query: ActivityQuery;
    /** Scroll the feed to this day (it has Activity, or is Today). */
    onshow: (date: string) => void;
  }
  let { open = $bindable(), anchor, today, weekStart, highlight, query, onshow }: Props = $props();

  let month = $state(untrack(() => today.slice(0, 7)));
  /** The day last tapped; null until one is. */
  let tapped = $state<string | null>(null);

  const days = createQuery(() => ({ ...activityDaysQuery(query, month), enabled: open }));
  const marked = $derived(new Set(days.data ?? []));

  // Forget the tap on closing, so the next opening starts from the day in view.
  $effect(() => {
    if (!open) tapped = null;
  });

  function pick(date: string) {
    tapped = date;
    if (marked.has(date) || date === today) {
      open = false;
      onshow(date);
    }
  }

  const empty = $derived(tapped !== null && tapped !== today && !marked.has(tapped) ? tapped : null);
</script>

<DatePicker
  bind:open
  {anchor}
  restoreFocus={() => anchor?.focus()}
  title="Go to date"
  {today}
  {weekStart}
  value={tapped ?? highlight}
  {marked}
  hue="--hue-settings"
  chips={false}
  closeOnPick={false}
  showToday
  ontoday={() => {
    open = false;
    onshow(today);
  }}
  onpick={pick}
  onmonthchange={(m) => (month = m)}
>
  {#snippet footer()}
    {#if empty}
      <p class="rounded-sm bg-surface-2 p-2.5 text-xs text-ink" aria-live="polite">
        No activity on <b>{dayText(empty, today)}</b>
      </p>
    {/if}
  {/snippet}
</DatePicker>
