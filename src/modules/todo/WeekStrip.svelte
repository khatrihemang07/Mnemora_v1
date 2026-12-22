<!--
  WeekStrip: Upcoming's sticky header, a strip of one week. Days before today are disabled, today can
  be picked, `selected` is highlighted and the strip shows its week whenever it changes (the page
  sets it as the list scrolls). Picking a day tells the page, which scrolls to it. The month grid
  (`WeekGrid`) takes the strip's place while `open`; picking a day there (or Esc) closes it. The week
  starts on the Week start Setting.
  Mac and web: one line, "Mon 21 · Tue 22 …", the highlighted day's number in an accent badge and
  today's in bold; the month label and ‹ Today › are the page's (`MonthButton`, `WeekNav`).
  A phone: its own month label and today button over seven days, each with a dot when it has Tasks; a
  swipe on the strip moves a week: the week follows the finger and settles (the Module pager's maths,
  lib/swipe.ts), and the strip is a `data-no-pager` region so that swipe never changes Module.
-->
<script lang="ts">
  import { tick, untrack } from 'svelte';
  import ChevronDown from '~icons/lucide/chevron-down';
  import { CLICK_GUARD_MS } from '../../lib/click-guard';
  import { cssTimeMs } from '../../lib/css-time';
  import { closeOnBack } from '../../lib/router';
  import { createPagerGesture, type PagerGesture } from '../../lib/swipe';
  import { addDays, type WeekStart } from '../../lib/ui/calendar';
  import WeekGrid from '../../lib/ui/WeekGrid.svelte';
  import { monthLabel } from '../../lib/ui/week-grid';
  import { dayText, weekdayShort, weekStartOf } from '../../lib/ui/when-grid';
  import { viewport } from '../../lib/viewport.svelte';
  import { weekOffset } from './upcoming-days';

  interface Props {
    today: string;
    weekStart: WeekStart;
    /** The last day that can be picked. */
    last: string;
    /** Days that have Tasks. */
    busy: ReadonlySet<string>;
    selected: string | null;
    onpick: (date: string) => void;
    /** The month grid is open in place of the strip. */
    open?: boolean;
    /** The month (`YYYY-MM`) in view in the open grid. */
    gridMonth?: string;
    /** The grid opened or closed: the page keeps the highlight where it is while the layout moves. */
    onexpand?: () => void;
  }
  let {
    today,
    weekStart,
    last,
    busy,
    selected,
    onpick,
    open = $bindable(false),
    gridMonth = $bindable(''),
    onexpand,
  }: Props = $props();

  /** A release settles over this many `--dur`, as the Module pager does. */
  const SETTLE_DURS = 2;

  /** Weeks after this one. */
  let offset = $state(0);
  let label = $state<HTMLButtonElement | null>(null);
  let track = $state<HTMLDivElement | null>(null);

  const maxOffset = $derived(weekOffset(today, last, weekStart));
  const start = $derived(addDays(weekStartOf(today, weekStart), offset * 7));
  const days = $derived(Array.from({ length: 7 }, (_, i) => addDays(start, i)));
  const month = $derived(monthLabel(open && gridMonth ? gridMonth : start));

  // The strip shows the week of the day the page highlights, when that changes.
  $effect(() => {
    if (selected !== null) offset = Math.min(weekOffset(today, selected, weekStart), maxOffset);
  });

  // What had focus when the grid opened, and whether the grid is being driven by keyboard: focus
  // goes back only then, so a mouse pick leaves no ring behind.
  let opener: Element | null = null;
  let byKeyboard = false;
  let was = false;
  // The grid is opened from here (phone) and from the page's month label (Mac and web).
  $effect.pre(() => {
    const now = open;
    untrack(() => {
      if (now === was) return;
      was = now;
      if (now) {
        gridMonth = (selected ?? today).slice(0, 7);
        opener = document.activeElement;
        byKeyboard = false;
      }
      onexpand?.();
    });
  });

  const setOpen = (next: boolean) => (open = next);

  function giveFocusBack() {
    if (viewport.isPhone) label?.focus();
    else if (byKeyboard && opener instanceof HTMLElement && opener.isConnected) opener.focus();
  }

  // Android Back closes the grid before it leaves the page.
  closeOnBack(
    () => open,
    () => setOpen(false),
  );

  async function pick(date: string) {
    const wasOpen = open;
    setOpen(false);
    // The strip shows the picked day's week even when the highlight was already on that day.
    offset = Math.min(weekOffset(today, date, weekStart), maxOffset);
    onpick(date);
    if (!wasOpen) return;
    // The grid's day button is gone: focus goes back to the label that opened it.
    await tick();
    giveFocusBack();
  }

  async function onkeydown(e: KeyboardEvent) {
    byKeyboard = true;
    if (e.key !== 'Escape' || !open) return;
    e.stopPropagation();
    setOpen(false);
    await tick();
    giveFocusBack();
  }

  // --- the swipe (phone) ---
  let gesture: PagerGesture | null = null;
  let pointer = -1;
  let locked = false;
  let clickGuardUntil = 0;

  const dur = () =>
    cssTimeMs(getComputedStyle(document.documentElement).getPropertyValue('--dur')) * SETTLE_DURS;
  const easing = () =>
    getComputedStyle(document.documentElement).getPropertyValue('--ease').trim() || 'ease-out';

  function place(x: number) {
    if (track) track.style.transform = x === 0 ? '' : `translate3d(${x}px,0,0)`;
  }

  /** Slides the track between two offsets, then leaves it at the second. */
  async function slide(from: number, to: number) {
    const ms = dur();
    if (!track || ms <= 0 || from === to) return place(to);
    const a = track.animate(
      [{ transform: `translate3d(${from}px,0,0)` }, { transform: `translate3d(${to}px,0,0)` }],
      { duration: ms, easing: easing(), fill: 'forwards' },
    );
    try {
      await a.finished;
    } catch {
      // cancelled: fall through to the end state
    }
    place(to);
    a.cancel();
  }

  let x = 0;
  /** Where the track's left edge was when the finger went down: the gesture's x is track-relative. */
  let originX = 0;
  /** A settle is running: a new touch waits for it. */
  let settling = false;
  function onpointerdown(e: PointerEvent) {
    if (e.pointerType !== 'touch' || !viewport.isPhone || !track || !e.isPrimary || settling) return;
    originX = track.getBoundingClientRect().left;
    gesture = createPagerGesture({
      width: track.clientWidth,
      hasPrev: offset > 0,
      hasNext: offset < maxOffset,
    });
    pointer = e.pointerId;
    locked = false;
    gesture.down(e.clientX - originX, e.clientY, e.timeStamp);
  }

  function onpointermove(e: PointerEvent) {
    if (!gesture || e.pointerId !== pointer) return;
    const r = gesture.move(e.clientX - originX, e.clientY, e.timeStamp);
    if (r.phase === 'vertical') return abort();
    if (r.phase !== 'locked') return;
    locked = true;
    x = r.offset;
    place(x);
  }

  async function onpointerup(e: PointerEvent) {
    if (!gesture || e.pointerId !== pointer) return;
    const step = gesture.up(e.clientX - originX, e.clientY, e.timeStamp);
    const wasLocked = locked;
    abort();
    if (!wasLocked || !track) return;
    clickGuardUntil = performance.now() + CLICK_GUARD_MS;
    const width = track.clientWidth;
    settling = true;
    try {
      if (step === 0) return await slide(x, 0);
      // The target is fixed now: the week the finger committed to, within the range.
      const target = Math.max(0, Math.min(maxOffset, offset + step));
      // Out the way the finger went, then the next week comes in from the other side.
      await slide(x, -step * width);
      offset = target;
      await slide(step * width, 0);
    } finally {
      settling = false;
    }
  }

  /** The system took the touch: a locked drag settles back where it was. */
  async function onpointercancel(e: PointerEvent) {
    if (e.pointerId !== pointer) return;
    const wasLocked = locked;
    abort();
    if (!wasLocked) return;
    settling = true;
    try {
      await slide(x, 0);
    } finally {
      settling = false;
    }
  }

  function abort() {
    gesture?.cancel();
    gesture = null;
    pointer = -1;
    locked = false;
  }

  function onclickcapture(e: MouseEvent) {
    if (performance.now() >= clickGuardUntil) return;
    e.preventDefault();
    e.stopPropagation();
  }
</script>

<div data-no-pager {onkeydown} onpointerdown={() => (byKeyboard = false)} role="presentation">
  {#if viewport.isPhone}
  <div class="flex items-center justify-between gap-2 pt-1">
    <button
      bind:this={label}
      type="button"
      aria-expanded={open}
      aria-controls="upcoming-month-grid"
      aria-label="{month}, {open ? 'close' : 'open'} the month grid"
      onclick={() => setOpen(!open)}
      class="inline-flex cursor-pointer items-center gap-1 rounded-sm px-1.5 py-1 text-sm font-semibold text-[color-mix(in_oklab,var(--hue-todo)_65%,var(--ink))] transition-colors duration-(--dur) ease-out hover:bg-hover"
    >
      {month}
      <ChevronDown
        class="size-3.5 transition-transform duration-(--dur) ease-out {open ? 'rotate-180' : ''}"
      />
    </button>
    <button
      type="button"
      aria-label="Go to today"
      title="Go to today"
      onclick={() => pick(today)}
      class="grid size-8 cursor-pointer place-items-center rounded-sm transition-colors duration-(--dur) ease-out hover:bg-hover"
    >
      <span
        aria-hidden="true"
        class="grid size-5 place-items-center rounded-[5px] border-[1.5px] border-t-[5px] border-hue-todo pt-px text-2xs leading-none font-semibold text-hue-todo tabular-nums"
      >
        {Number(today.slice(8))}
      </span>
    </button>
  </div>
  {/if}

  {#if open}
    <WeekGrid
      id="upcoming-month-grid"
      {today}
      {last}
      {weekStart}
      {selected}
      marked={busy}
      reveal={selected ?? today}
      hue="--hue-todo"
      onpick={pick}
      onmonth={(m) => (gridMonth = m)}
      class="border-b border-line pb-1.5"
    />
  {:else if viewport.isPhone}
    <div class="border-b border-line py-1.5" role="group" aria-label="Week of {month}">
      <div class="overflow-hidden">
        <div
          bind:this={track}
          role="presentation"
          class="grid grid-cols-7 gap-0.5 touch-pan-y"
          {onpointerdown}
          {onpointermove}
          {onpointerup}
          {onpointercancel}
          {onclickcapture}
        >
          {#each days as date (date)}
            {@const off = date < today || date > last}
            {@const chosen = selected === date}
            <button
              type="button"
              disabled={off}
              aria-pressed={chosen}
              aria-label={dayText(date, today) + (busy.has(date) ? ', has Tasks' : '')}
              onclick={() => pick(date)}
              class="relative flex cursor-pointer flex-col items-center gap-px rounded-sm pt-1 pb-1.5 transition-colors duration-(--dur) ease-out
                hover:bg-hover disabled:cursor-default disabled:opacity-35 disabled:hover:bg-transparent"
            >
              <small class="text-2xs font-semibold text-faint uppercase">{weekdayShort(date)}</small>
              <b
                class="grid size-7 place-items-center rounded-full text-sm font-semibold tabular-nums
                  {date === today ? 'shadow-[inset_0_0_0_1.5px_var(--hue-todo)]' : ''}
                  {chosen ? 'bg-hue-todo text-on-accent' : ''}"
              >
                {Number(date.slice(8))}
              </b>
              <i
                aria-hidden="true"
                class="absolute bottom-0.5 size-1 rounded-full {busy.has(date) ? 'bg-hue-todo' : 'bg-transparent'}"
              ></i>
            </button>
          {/each}
        </div>
      </div>
    </div>
  {:else}
    <div class="grid grid-cols-7 border-b border-line py-1" role="group" aria-label="Week of {month}">
      {#each days as date (date)}
        {@const off = date < today || date > last}
        {@const chosen = selected === date}
        <button
          type="button"
          disabled={off}
          aria-pressed={chosen}
          aria-label={dayText(date, today) + (busy.has(date) ? ', has Tasks' : '')}
          onclick={() => pick(date)}
          class="flex h-6 cursor-pointer items-center justify-center gap-1 whitespace-nowrap rounded-sm text-xs transition-colors duration-(--dur) ease-out
            hover:bg-hover disabled:cursor-default disabled:opacity-35 disabled:hover:bg-transparent {date === today ? 'font-bold text-ink' : 'text-muted'}"
        >
          {weekdayShort(date)}
          <span class="grid h-[18px] min-w-[18px] place-items-center rounded-sm px-0.5 tabular-nums {chosen ? 'bg-accent font-semibold text-on-accent' : ''}">
            {Number(date.slice(8))}
          </span>
        </button>
      {/each}
    </div>
  {/if}
</div>
