<!--
  NextReschedule: the When picker (a popover on a desktop, the Date sheet on a phone) for the
  Reschedule action of a Next item. A day only: no time, no Repeat, no "No date". It opens at once
  and tells its caller the day picked, or that it closed.
-->
<script lang="ts">
  import { untrack } from 'svelte';
  import WhenPicker from '../../lib/ui/WhenPicker.svelte';
  import { useLocalContext } from './reflections-local.svelte';

  interface Props {
    anchor: HTMLElement | null;
    onpick: (date: string) => void;
    onclose: () => void;
  }

  let { anchor, onpick, onclose }: Props = $props();

  const local = useLocalContext();
  let open = $state(true);
  const now = $derived(
    `${String(new Date().getHours()).padStart(2, '0')}:${String(new Date().getMinutes()).padStart(2, '0')}`,
  );

  // Closed by Esc, a click outside or a pick: the caller drops the picker.
  $effect(() => {
    if (!open) untrack(onclose);
  });
</script>

<WhenPicker
  bind:open
  {anchor}
  value={{ date: null, time: null, repeat: null }}
  title="Reschedule"
  today={local.today}
  {now}
  weekStart={local.weekStart}
  timeFormat={local.timeFormat}
  showTime={false}
  showRepeat={false}
  allowClear={false}
  quickApplies
  onchange={() => {}}
  ondone={(next) => {
    if (next.date) onpick(next.date);
  }}
/>
