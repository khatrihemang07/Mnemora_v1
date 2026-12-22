<!--
  WeekNav: Upcoming's bordered "‹ │ Today │ ›" on Mac and web, at the right of the month label and,
  once that has scrolled away, in the top bar. ‹ › go a week back or on (`weekStep`: each is disabled
  where there is no such week, ‹ on the current one); Today goes to today.
-->
<script lang="ts">
  import ChevronLeft from '~icons/lucide/chevron-left';
  import ChevronRight from '~icons/lucide/chevron-right';

  interface Props {
    /** The day ‹ goes to, or null on the current week. */
    prev: string | null;
    /** The day › goes to, or null on the last week. */
    next: string | null;
    today: string;
    onpick: (date: string) => void;
  }
  let { prev, next, today, onpick }: Props = $props();

  const part =
    'grid h-full cursor-pointer place-items-center transition-colors duration-(--dur) ease-out hover:bg-hover hover:text-ink disabled:cursor-default disabled:opacity-35 disabled:hover:bg-transparent disabled:hover:text-muted';
</script>

{#snippet divider()}<span aria-hidden="true" class="h-3.5 w-px bg-line"></span>{/snippet}

<div class="flex h-7 shrink-0 items-center rounded-sm border border-line text-muted" role="group" aria-label="Week" data-week-nav>
  <button type="button" aria-label="Previous week" disabled={prev === null} onclick={() => prev && onpick(prev)} class="{part} w-7 rounded-l-sm">
    <ChevronLeft class="size-3.5" />
  </button>
  {@render divider()}
  <button type="button" aria-label="Go to today" onclick={() => onpick(today)} class="{part} px-2.5 text-xs font-semibold text-ink">
    Today
  </button>
  {@render divider()}
  <button type="button" aria-label="Next week" disabled={next === null} onclick={() => next && onpick(next)} class="{part} w-7 rounded-r-sm">
    <ChevronRight class="size-3.5" />
  </button>
</div>
