<!--
  WhenCalendar: the phone Date sheet's calendar card. The weekday letters (M to S) and the info line
  ("Fri 11 Dec · 2 tasks") stay on top of an endless list of months that starts at the current
  week; past days are blank. The picked day is a filled teal circle, a day with Tasks carries a dot,
  and the days a Repeat lands on a dotted ring. Once the card scrolls past the top of the sheet, its
  weekday row and info line stick under the sheet's grab handle (`--grip-h`), and the month in view
  ("January 2027") with a ^ that scrolls back to the top fades in above them; rows pass beneath. The
  month's own label in the list then hides, so it is never shown twice. The title row hangs above the
  header (no layout change when it appears). `onmore` is asked when the end
  comes within a screen, so the host appends months. Rows carry `data-week` for the host's opening height.
-->
<script lang="ts">
  import { onMount, tick } from 'svelte';
  import ChevronUp from '~icons/lucide/chevron-up';
  import { keyboard } from '../keyboard.svelte';
  import { weekdayLabels, type WeekStart } from './calendar';
  import { prefersReducedMotion } from './reduced-motion';
  import { dayText } from './when-grid';
  import type { MonthBlock } from './when-sheet';

  interface Props {
    months: MonthBlock[];
    today: string;
    weekStart: WeekStart;
    picked: string | null;
    rings: ReadonlySet<string>;
    counts?: ReadonlyMap<string, number>;
    info: string;
    onpick: (date: string) => void;
    onmore: () => void;
  }
  let { months, today, weekStart, picked, rings, counts, info, onpick, onmore }: Props = $props();

  /** Scrolled this close to the end (px), more months are added. */
  const NEAR_END_PX = 900;

  let root = $state<HTMLElement | null>(null);
  let head = $state<HTMLElement | null>(null);
  let stuck = $state(false);
  let current = $state('');
  let check: () => void = () => {};

  const letters = $derived(weekdayLabels(weekStart).map((l) => l.slice(0, 1)));
  const heading = $derived(months.find((m) => m.key === current)?.title ?? months[0]?.title ?? '');
  const dotLabel = (n: number) => `${n} ${n === 1 ? 'Task' : 'Tasks'}`;

  /** The box the Sheet scrolls (the panel moved by the finger). */
  const sheetScroller = () => root?.closest<HTMLElement>('[data-sheet-scroll]');

  onMount(() => {
    const scroller = sheetScroller();
    if (!scroller) return;
    let frame = 0;
    const update = () => {
      frame = 0;
      // By the window's height, not the panel's: before the sheet is measured the panel is as tall
      // as its content, which would ask for months without end.
      if (scroller.scrollHeight - scroller.scrollTop - window.innerHeight < NEAR_END_PX) onmore();
      if (!head || !root) return;
      const stickAt = scroller.getBoundingClientRect().top + Number.parseFloat(getComputedStyle(head).top);
      stuck = root.getBoundingClientRect().top + root.clientTop < stickAt - 0.5;
      const bottom = head.getBoundingClientRect().bottom;
      let key = '';
      for (const block of root.querySelectorAll<HTMLElement>('[data-month]')) {
        const label = block.querySelector('[data-mlabel]');
        if (!label || label.getBoundingClientRect().top <= bottom + 1) key = block.dataset.month ?? key;
      }
      if (key) current = key;
    };
    const onscroll = () => {
      if (!frame) frame = requestAnimationFrame(update);
    };
    check = onscroll;
    scroller.addEventListener('scroll', onscroll, { passive: true });
    onscroll();
    return () => {
      scroller.removeEventListener('scroll', onscroll);
      if (frame) cancelAnimationFrame(frame);
    };
  });

  // Months just added: look again, in case the end is still near (a short list on a tall screen).
  $effect(() => {
    void months.length;
    void tick().then(() => check());
  });

  // With the keyboard up a tap must not take focus from the date field: the keyboard leaving mid-way
  // would stop the scroll. With it down the button takes focus as usual, which keeps it down.
  const keepFocus = (e: Event) => {
    if (keyboard.open) e.preventDefault();
  };

  function toTop() {
    sheetScroller()?.scrollTo({ top: 0, behavior: prefersReducedMotion() ? 'auto' : 'smooth' });
  }
</script>

<div bind:this={root} class="relative mx-2 mt-2 rounded-md border border-line bg-surface-2 shadow-card">
  <div
    bind:this={head}
    class="sticky z-[3] rounded-t-md bg-surface-2 px-1 pt-2 pb-0.5"
    style="top: calc(var(--grip-h, 0px) + var(--calendar-title-h))"
  >
    <!-- The title hangs 1px into the grab handle and the header: at a fraction of a device pixel, rows
         would show in the joins. Its backing is there at once; only the title itself fades in. -->
    <div
      inert={!stuck}
      class="absolute -inset-x-px bottom-[calc(100%-1px)] h-[calc(var(--calendar-title-h)+2px)] bg-pop pt-px {stuck ? '' : 'invisible'}"
    >
      <div class="h-full rounded-t-md border-x border-t border-line bg-surface-2">
        <div
          class="relative flex h-full items-center justify-center font-content text-md font-bold transition-opacity duration-(--dur) ease-out
            {stuck ? 'opacity-100' : 'opacity-0'}"
        >
          <span>{heading}</span>
          <button
            type="button"
            aria-label="Back to the top"
            onpointerdown={keepFocus}
            onclick={toTop}
            class="absolute right-1 grid size-11 cursor-pointer place-items-center rounded-full text-ink active:bg-active"
          >
            <ChevronUp class="size-5" />
          </button>
        </div>
      </div>
    </div>
    <div aria-hidden="true" class="grid grid-cols-7 text-center">
      {#each letters as l, i (i)}<span class="pt-1.5 pb-0.5 text-[0.8125rem] text-muted">{l}</span>{/each}
    </div>
    <p class="pt-1 pb-2.5 text-center text-[0.8125rem] text-muted" aria-live="polite">{info}</p>
  </div>

  {#each months as m, mi (m.key)}
    <div data-month={m.key} class="px-1">
      {#if mi > 0}
        <div
          data-mlabel
          class="pt-4 pb-1.5 text-center font-content text-md font-bold {stuck && current === m.key ? 'invisible' : ''}"
        >
          {m.title}
        </div>
      {/if}
      {#each m.weeks as week, wi (wi)}
        <div data-week class="grid grid-cols-7">
          {#each week as date, di (di)}
            {#if date === null}
              <span class="h-[38px]"></span>
            {:else}
              {@const n = counts?.get(date) ?? 0}
              {@const chosen = picked === date}
              <button
                type="button"
                data-date={date}
                aria-pressed={chosen}
                aria-current={date === today ? 'date' : undefined}
                aria-label="{dayText(date, today)}{n ? `, ${dotLabel(n)}` : ''}{rings.has(date) ? ', repeats' : ''}"
                onclick={() => onpick(date)}
                class="relative grid h-[38px] cursor-pointer place-items-center"
              >
                <span
                  class="grid size-[34px] place-items-center rounded-full border-[1.5px] text-md tabular-nums transition-colors duration-(--dur) ease-out
                    {chosen
                    ? 'border-hue-todo bg-hue-todo font-bold text-on-accent'
                    : rings.has(date)
                      ? 'border-dotted border-hue-todo'
                      : 'border-transparent'}
                    {date === today && !chosen ? 'font-bold text-hue-todo' : ''}"
                >
                  {Number(date.slice(8))}
                </span>
                {#if n > 0}
                  <i
                    aria-hidden="true"
                    class="absolute left-1/2 -ml-0.5 size-1 rounded-full {chosen ? 'bottom-[3px] bg-on-accent' : 'bottom-0 bg-faint'}"
                  ></i>
                {/if}
              </button>
            {/if}
          {/each}
        </div>
      {/each}
    </div>
  {/each}
  <div class="h-2"></div>
</div>
