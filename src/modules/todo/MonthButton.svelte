<!--
  MonthButton: Upcoming's "December 2026 ▾" on Mac and web, which opens and closes the month grid in
  place of the week strip. Under the big title it is 13px in the ink colour, the month bold and the
  year regular; `quiet` is its grey 12px form under the collapsed title in the top bar. Its focus
  ring shows for the keyboard only (`:focus-visible`), and Esc on it closes the grid.
-->
<script lang="ts">
  import ChevronDown from '~icons/lucide/chevron-down';
  import { monthParts } from './upcoming-days';

  interface Props {
    /** A day or `YYYY-MM` of the month to name. */
    date: string;
    open: boolean;
    quiet?: boolean;
    ontoggle: (open: boolean) => void;
  }
  let { date, open, quiet = false, ontoggle }: Props = $props();

  const label = $derived(monthParts(date));

  function onkeydown(e: KeyboardEvent) {
    if (e.key !== 'Escape' || !open) return;
    e.stopPropagation();
    ontoggle(false);
  }
</script>

<button
  type="button"
  aria-expanded={open}
  aria-controls="upcoming-month-grid"
  aria-label="{label.month} {label.year}, {open ? 'close' : 'open'} the month grid"
  onclick={() => ontoggle(!open)}
  {onkeydown}
  class="pointer-events-auto inline-flex max-w-full cursor-pointer items-center gap-1 rounded-sm px-1 transition-colors duration-(--dur) ease-out hover:bg-hover
    {quiet ? 'text-xs leading-4 text-muted hover:text-ink' : '-ml-1 py-0.5 text-[0.8125rem] text-ink'}"
>
  <span class="truncate"><span class={quiet ? '' : 'font-bold'}>{label.month}</span> {label.year}</span>
  <ChevronDown
    class="size-3.5 shrink-0 transition-transform duration-(--dur) ease-out {open ? 'rotate-180' : ''}"
  />
</button>
