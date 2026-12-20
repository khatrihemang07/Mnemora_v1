<!--
  ReflectionPager: the row under the kind control: ‹ Tue 15 Dec › and a calendar button. The label is
  a button too; both open the picker. Forward stops at the current period and back at the earliest
  record (`canForward`, `canBack`). On a phone the row is a `data-no-pager` strip: a sideways swipe on
  it steps the date (the page attaches `swipeSurface` around it, so the document follows the finger
  like the Module pager's; this row only marks the region), and the click that ends a swipe is
  swallowed there. A swipe on the page still changes Module. `ref` is the strip, where the picker
  hangs.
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

<div bind:this={ref} data-no-pager role="presentation" class="touch-pan-y phone:w-full">
<!-- A fixed grid: a spacer as wide as the calendar button keeps ‹ label › centred, and the label's column never changes width, so the arrows stay put whatever the kind. -->
<div
    class="mx-auto grid w-fit max-w-full grid-cols-[2.25rem_2.25rem_minmax(0,11rem)_2.25rem_2.25rem] items-center gap-1 phone:grid-cols-[2.75rem_2.75rem_minmax(0,11rem)_2.75rem_2.75rem]"
  >
    <span aria-hidden="true"></span>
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
      class="w-full min-w-0 font-content! text-base! font-medium! phone:h-11!"
      aria-label="Choose a date, now {label}"
      aria-haspopup="dialog"
      aria-expanded={pickerOpen}
      aria-live="polite"
      onclick={onpicker}><span class="truncate">{label}</span></Button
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
</div>
