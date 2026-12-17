<!--
  ReflectionPager: the row under the kind control: ‹ Tue 15 Dec › and a calendar button. The label is
  a button too; both open the picker. Forward stops at the current period and back at the earliest
  record (`canForward`, `canBack`). A small component of its own so the phone can make it a strip
  whose swipe steps the date. `ref` is the row, where the picker hangs.
-->
<script lang="ts">
  import CalendarDays from '~icons/lucide/calendar-days';
  import ChevronLeft from '~icons/lucide/chevron-left';
  import ChevronRight from '~icons/lucide/chevron-right';
  import Button from '../../lib/ui/Button.svelte';
  import IconButton from '../../lib/ui/IconButton.svelte';

  interface Props {
    label: string;
    /** "Day", "Week" or "Month": names the arrows. */
    noun: string;
    canBack: boolean;
    canForward: boolean;
    pickerOpen: boolean;
    onstep: (direction: -1 | 1) => void;
    onpicker: () => void;
    ref?: HTMLElement | null;
  }
  let { label, noun, canBack, canForward, pickerOpen, onstep, onpicker, ref = $bindable(null) }: Props =
    $props();
</script>

<div bind:this={ref} data-no-pager class="flex items-center justify-center gap-1">
  <IconButton
    icon={ChevronLeft}
    label="Previous {noun}"
    shortcut="←"
    class="phone:size-11"
    disabled={!canBack}
    onclick={() => onstep(-1)}
  />
  <Button
    variant="ghost"
    class="min-w-36 font-content! text-base! font-medium!"
    aria-label="Choose a date, now {label}"
    aria-haspopup="dialog"
    aria-expanded={pickerOpen}
    aria-live="polite"
    onclick={onpicker}>{label}</Button
  >
  <IconButton
    icon={ChevronRight}
    label="Next {noun}"
    shortcut="→"
    class="phone:size-11"
    disabled={!canForward}
    onclick={() => onstep(1)}
  />
  <IconButton
    icon={CalendarDays}
    label="Choose a date"
    shortcut="/"
    class="phone:size-11"
    aria-expanded={pickerOpen}
    onclick={onpicker}
  />
</div>
