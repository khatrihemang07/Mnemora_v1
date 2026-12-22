<!--
  WhenHost: the When picker wired to Todo: today and the clock, the Week start and time format
  Settings, Rust's parser for the "Type a date" field, and the dots, loaded for the months on show (leaving out `exclude`, the Task being
  dated). The row hover icon, the row menu and Reschedule use it, so the picker works the same
  everywhere. `onchange` gets the next date and time.
-->
<script lang="ts">
  import { createQuery } from '@tanstack/svelte-query';
  import WhenPicker, { type WhenValue } from '../../lib/ui/WhenPicker.svelte';
  import { todoClock } from './clock.svelte';
  import { todoPrefs } from './prefs.svelte';
  import { dayCountsQuery } from './queries';
  import { typedWhen } from './when-typed';

  interface Props {
    open: boolean;
    anchor: HTMLElement | null;
    value?: WhenValue;
    /** The Task being dated, so its own date does not add a dot. */
    exclude?: string | null;
    title?: string;
    /** Offer "No date" on a phone even when none is set (Reschedule). */
    alwaysClear?: boolean;
    restoreFocus?: () => void;
    /** The pick that ends the picker (see WhenPicker); `onchange` also hears Time and Repeat picks. */
    ondone?: (next: WhenValue) => void;
    onchange: (next: WhenValue) => void;
  }
  let {
    open = $bindable(),
    anchor,
    value = { date: null, time: null, repeat: null },
    exclude = null,
    title = 'When',
    alwaysClear = false,
    restoreFocus,
    onchange,
    ondone,
  }: Props = $props();

  let range = $state.raw<{ from: string; to: string } | null>(null);
  const counts = createQuery(() => ({
    ...dayCountsQuery(range?.from ?? '', range?.to ?? '', exclude),
    enabled: open && range !== null,
  }));
  const dots = $derived(new Map((counts.data ?? []).map((d) => [d.date, d.count])));
</script>

<WhenPicker
  bind:open
  {anchor}
  {value}
  {title}
  today={todoClock.today}
  now={todoClock.hm}
  weekStart={todoPrefs.weekStart}
  timeFormat={todoPrefs.timeFormat}
  parse={typedWhen}
  counts={dots}
  {alwaysClear}
  {restoreFocus}
  {onchange}
  {ondone}
  onrange={(from, to) => (range = { from, to })}
/>
