<!--
  WhenMonths: the calendar of the desktop When popover: one month on show that scrolls on to later
  ones (two years at most, unless the picked day is further). A header names the month at the top ("Dec 2026") with ‹ (the month before), ○ (today) and ›,
  over the weekday letters. The first month starts at the current week and past days are blank; today
  is ringed, the picked day filled, a day with Tasks carries a dot (amber at three or more) and a day
  a Repeat lands on a fainter ring. Arrow keys walk the days, into months not drawn yet. It opens at
  the picked day's month. `onrange` asks for the Task counts of the months drawn.
-->
<script lang="ts">
  import { onDestroy, onMount, tick, untrack } from 'svelte';
  import ChevronLeft from '~icons/lucide/chevron-left';
  import ChevronRight from '~icons/lucide/chevron-right';
  import Circle from '~icons/lucide/circle';
  import { moveFocus, type WeekStart, weekdayLabels } from './calendar';
  import IconButton from './IconButton.svelte';
  import { prefersReducedMotion } from './reduced-motion';
  import { dayText, monthShort } from './when-grid';
  import { datesBetween, type RepeatRule } from './when-repeat';
  import { countsRange, endlessMonths, monthAt, monthsToShow, moreMonths } from './when-sheet';

  interface Props {
    today: string;
    weekStart: WeekStart;
    picked: string | null;
    repeat: RepeatRule | null;
    counts?: ReadonlyMap<string, number>;
    onpick: (date: string) => void;
    onrange?: (from: string, to: string) => void;
  }
  let { today, weekStart, picked, repeat, counts, onpick, onrange }: Props = $props();

  /** Scrolled this close to the end (px), more months are added. */
  const NEAR_END_PX = 80;

  let scroller = $state<HTMLElement | null>(null);
  let count = $state(untrack(() => monthsToShow(today, picked)));
  /** The month at the top of the view. */
  let top = $state(0);

  const months = $derived(endlessMonths(today, weekStart, count));
  const range = $derived(countsRange(today, count));
  const rings = $derived(
    new Set(repeat && picked ? datesBetween(repeat, picked, range.from, range.to) : []),
  );
  const letters = $derived(weekdayLabels(weekStart).map((l) => l.slice(0, 1)));
  const shortTitle = (key: string) => `${monthShort(`${key}-01`)} ${key.slice(0, 4)}`;
  const heading = $derived(shortTitle(months[top]?.key ?? today.slice(0, 7)));
  const tabDate = $derived(picked !== null && picked >= today ? picked : today);
  const dotLabel = (n: number) => `${n} ${n === 1 ? 'Task' : 'Tasks'}`;

  $effect(() => {
    const { from, to } = range;
    untrack(() => onrange?.(from, to));
  });

  const blocks = () => scroller?.querySelectorAll<HTMLElement>('[data-month]') ?? [];

  // Scroll events come faster than frames: read the page once per frame.
  let frame = 0;
  onDestroy(() => cancelAnimationFrame(frame));
  function onscroll() {
    frame ||= requestAnimationFrame(follow);
  }
  function follow() {
    frame = 0;
    const el = scroller;
    if (!el) return;
    // The scroller's children are the months.
    top = monthAt(el.scrollTop, el.childElementCount, top, (i) => (el.children[i] as HTMLElement).offsetTop);
    if (el.scrollHeight - el.scrollTop - el.clientHeight < NEAR_END_PX) count = moreMonths(count);
  }

  async function show(index: number, smooth = true) {
    if (index >= count) count = index + 1;
    await tick();
    const block = blocks()[index];
    if (!block || !scroller) return;
    scroller.scrollTo({
      top: block.offsetTop,
      behavior: smooth && !prefersReducedMotion() ? 'smooth' : 'auto',
    });
  }

  onMount(() => {
    const at = months.findIndex((m) => picked?.startsWith(m.key));
    if (at > 0) void show(at, false);
  });

  async function onkeydown(e: KeyboardEvent) {
    if (e.altKey || e.ctrlKey || e.metaKey || !e.key.startsWith('Arrow')) return;
    const from = (e.target as HTMLElement).dataset.date;
    if (!from) return;
    const to = moveFocus(from, e.key, weekStart);
    if (!to || to < today) return;
    e.preventDefault();
    if (to > range.to || !months.some((m) => to.startsWith(m.key))) count = moreMonths(count);
    await tick();
    scroller?.querySelector<HTMLElement>(`[data-date="${to}"]`)?.focus();
  }
</script>

<div class="flex min-h-32 shrink basis-60 flex-col px-2 pt-1">
  <div class="flex flex-none items-center pl-1">
    <b class="flex-1 text-xs font-semibold" aria-live="polite">{heading}</b>
    <IconButton
      icon={ChevronLeft}
      label="Previous month"
      size="sm"
      class="size-5.5 text-faint"
      tooltip={false}
      disabled={top === 0}
      onclick={() => void show(top - 1)}
    />
    <IconButton
      icon={Circle}
      label="Go to today"
      size="sm"
      class="size-5.5 text-faint [&_svg]:size-2.5"
      tooltip={false}
      onclick={() => void show(0)}
    />
    <IconButton
      icon={ChevronRight}
      label="Next month"
      size="sm"
      class="size-5.5 text-faint"
      tooltip={false}
      onclick={() => void show(top + 1)}
    />
  </div>
  <div aria-hidden="true" class="grid flex-none grid-cols-7 border-b border-hairline">
    {#each letters as l, i (i)}
      <span class="py-0.5 text-center text-2xs font-semibold text-faint">{l}</span>
    {/each}
  </div>
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
  <!-- No scrollbar: a classic one would take 12px from the days but not from the weekday letters, and
       WKWebView kept the columns at their old width when it appeared, cutting Sunday off. `!`
       because app.css's unlayered `* { scrollbar-width: thin }` beats a plain utility. -->
  <div bind:this={scroller} role="group" aria-label="Calendar" class="relative min-h-0 flex-1 overflow-y-auto overscroll-contain [scrollbar-width:none]! [&::-webkit-scrollbar]:hidden" {onscroll} {onkeydown}>
    {#each months as m, mi (m.key)}
      <div data-month={m.key}>
        {#if mi > 0}
          <div class="border-b border-hairline px-1 pt-2 pb-0.5 text-xs font-semibold">{monthShort(`${m.key}-01`)}</div>
        {/if}
        {#each m.weeks as week, wi (wi)}
          <div class="grid grid-cols-7">
            {#each week as date, di (di)}
              {#if date === null}
                <span class="h-7"></span>
              {:else}
                {@const n = counts?.get(date) ?? 0}
                {@const chosen = picked === date}
                <button
                  type="button"
                  data-date={date}
                  tabindex={date === tabDate ? 0 : -1}
                  aria-pressed={chosen}
                  aria-current={date === today ? 'date' : undefined}
                  aria-label="{dayText(date, today)}{n ? `, ${dotLabel(n)}` : ''}{rings.has(date) ? ', repeats' : ''}"
                  title="{dayText(date, today)}{n ? ` · ${dotLabel(n)}` : ''}"
                  onclick={() => onpick(date)}
                  class="relative grid size-7 cursor-pointer place-items-center justify-self-center rounded-full text-xs tabular-nums transition-colors duration-(--dur) ease-out
                    {chosen ? 'bg-(--wp-hue) font-semibold text-on-accent' : 'hover:bg-hover'}
                    {date === today && !chosen ? 'font-bold text-(--wp-hue) shadow-[inset_0_0_0_1.2px_var(--wp-hue)]' : ''}
                    {rings.has(date) && !chosen && date !== today ? 'shadow-[inset_0_0_0_1.2px_color-mix(in_oklch,var(--wp-hue)_50%,transparent)]' : ''}"
                >
                  {Number(date.slice(8))}
                  {#if n > 0}
                    <span
                      aria-hidden="true"
                      class="absolute bottom-0.5 left-1/2 -ml-[1.5px] size-[3px] rounded-full {chosen
                        ? 'bg-on-accent'
                        : n >= 3
                          ? 'bg-warning'
                          : 'bg-faint'}"
                    ></span>
                  {/if}
                </button>
              {/if}
            {/each}
          </div>
        {/each}
      </div>
    {/each}
  </div>
</div>
