<!--
  WhenCalendar: the phone Date sheet's calendar card. The weekday letters (M to S) and the info line
  ("Fri 11 Dec · 2 tasks") stay on top of an endless list of months that starts at the current
  week; past days are blank. The picked day is a filled teal circle, a day with Tasks carries a dot,
  and the days a Repeat lands on a dotted ring. Once the card scrolls past the top of the sheet, its
  weekday row sticks with the month in view ("January 2027") and a ^ that scrolls back to the top; the
  month's own label in the list then hides, so it is never shown twice. `onmore` is asked when the end
  comes within a screen, so the host appends months. Rows carry `data-week` for the host's opening height.
-->
<script lang="ts">
  import { onMount, tick } from 'svelte';
  import ChevronUp from '~icons/lucide/chevron-up';
  import { weekdayLabels, type WeekStart } from './calendar';
  import { cssPx } from './css-px';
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
  let sentinel = $state<HTMLElement | null>(null);
  let head = $state<HTMLElement | null>(null);
  let stuck = $state(false);
  let current = $state('');
  let check: () => void = () => {};

  const letters = $derived(weekdayLabels(weekStart).map((l) => l.slice(0, 1)));
  const heading = $derived(months.find((m) => m.key === current)?.title ?? months[0]?.title ?? '');
  const dotLabel = (n: number) => `${n} ${n === 1 ? 'Task' : 'Tasks'}`;

  onMount(() => {
    const scroller = root?.closest<HTMLElement>('[data-editor-popup]');
    if (!scroller || !sentinel) return;
    const capH = cssPx('env(safe-area-inset-top)');
    const io = new IntersectionObserver(
      (entries) => {
        const e = entries[entries.length - 1];
        stuck = !!e && !e.isIntersecting && e.boundingClientRect.bottom <= (e.rootBounds?.top ?? 0) + 1;
      },
      { root: scroller, rootMargin: `-${capH}px 0px 0px 0px` },
    );
    io.observe(sentinel);
    let frame = 0;
    const onscroll = () => {
      if (frame) return;
      frame = requestAnimationFrame(() => {
        frame = 0;
        if (scroller.scrollHeight - scroller.scrollTop - scroller.clientHeight < NEAR_END_PX) onmore();
        if (!stuck || !head || !root) return;
        const bottom = head.getBoundingClientRect().bottom;
        let key = '';
        for (const block of root.querySelectorAll<HTMLElement>('[data-month]')) {
          const label = block.querySelector('[data-mlabel]');
          if (!label || label.getBoundingClientRect().top <= bottom + 1) key = block.dataset.month ?? key;
        }
        if (key) current = key;
      });
    };
    check = onscroll;
    scroller.addEventListener('scroll', onscroll, { passive: true });
    onscroll();
    return () => {
      io.disconnect();
      scroller.removeEventListener('scroll', onscroll);
      if (frame) cancelAnimationFrame(frame);
    };
  });

  // Months just added: look again, in case the end is still near (a short list on a tall screen).
  $effect(() => {
    void months.length;
    void tick().then(() => check());
  });

  function toTop() {
    const scroller = root?.closest<HTMLElement>('[data-editor-popup]');
    const sheet = root?.closest<HTMLElement>('section');
    if (!scroller || !sheet) return;
    const capH = cssPx('env(safe-area-inset-top)');
    scroller.scrollTo({
      top: sheet.offsetTop - capH,
      behavior: prefersReducedMotion() ? 'auto' : 'smooth',
    });
  }
</script>

<div bind:this={root} class="relative mx-2 mt-2 rounded-md border border-line bg-surface-2 shadow-card">
  <i bind:this={sentinel} aria-hidden="true" class="-mb-px block h-px"></i>
  <div
    bind:this={head}
    class="sticky z-[3] rounded-t-md bg-surface-2 px-1 pt-2 pb-0.5"
    style="top: env(safe-area-inset-top)"
  >
    {#if stuck}
      <div class="relative flex min-h-11 items-center justify-center font-content text-md font-bold">
        <span>{heading}</span>
        <button
          type="button"
          aria-label="Back to the top"
          onclick={toTop}
          class="absolute right-1 grid size-11 cursor-pointer place-items-center rounded-full text-ink active:bg-active"
        >
          <ChevronUp class="size-5" />
        </button>
      </div>
    {/if}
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
