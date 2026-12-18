<!--
  WhenSheet: the phone's When picker, a "Date" bottom sheet (WhenPicker draws it on a phone; the
  desktop keeps its popover). From the top: a large pill field with the pick ("12 Dec, every Fri at
  9:00") that also takes typed text (`parse` reads it), the quick days as separate rows, and a calendar
  card (WhenCalendar: an endless list of months). Pinned at the bottom: "Add time" (WhenTimeSheet,
  shown as a chip with ×), "Repeat" (WhenRepeatMenu, shown as a chip with ×; Custom… opens the full
  WhenRepeatPanel in a sheet) and a floating Save. Nothing is applied until Save: closing any other
  way changes nothing, and a Task with no date opens with Today picked. `value` is what is set now;
  `onchange` gets the next value; `counts` and `onrange` serve the dots as in WhenPicker.
  The sheet opens through the bottom of the calendar's second week plus the footer (through the week
  holding the second upcoming ring when it opens with a Repeat), at most 90% of the screen. Setting or
  clearing a Repeat while it is open keeps that height.
-->
<script lang="ts">
  import { tick, untrack } from 'svelte';
  import Calendar from '~icons/lucide/calendar';
  import CalendarArrowUp from '~icons/lucide/calendar-arrow-up';
  import CalendarCheck from '~icons/lucide/calendar-check';
  import CircleSlash from '~icons/lucide/circle-slash';
  import Clock from '~icons/lucide/clock';
  import Repeat from '~icons/lucide/repeat';
  import Sofa from '~icons/lucide/sofa';
  import Sun from '~icons/lucide/sun';
  import X from '~icons/lucide/x';
  import type { TimeFormat } from '../time/format';
  import type { WeekStart } from './calendar';
  import Sheet from './Sheet.svelte';
  import SheetHeading from './SheetHeading.svelte';
  import type { WhenValue } from './WhenPicker.svelte';
  import WhenCalendar from './WhenCalendar.svelte';
  import WhenRepeatMenu from './WhenRepeatMenu.svelte';
  import WhenRepeatPanel from './WhenRepeatPanel.svelte';
  import WhenTimeSheet from './WhenTimeSheet.svelte';
  import { type ParsedWhen, simpleWhenParser, type WhenParser } from './when-parse';
  import { datesBetween, type RepeatRule, shortRepeatLabel } from './when-repeat';
  import {
    countsRange,
    dateOpenHeight,
    endlessMonths,
    appliesAtOnce,
    FIRST_MONTHS,
    infoLine,
    openWeekIndex,
    fieldText,
    openingDraft,
    phoneQuickRows,
    savesPick,
    pickText,
  } from './when-sheet';
  import { formatHm } from './when-time';

  interface Props {
    open: boolean;
    value: WhenValue;
    today: string;
    now: string;
    weekStart: WeekStart;
    timeFormat: TimeFormat;
    counts?: ReadonlyMap<string, number>;
    onchange: (next: WhenValue) => void;
    onrange?: (from: string, to: string) => void;
    title?: string;
    parse?: WhenParser;
    showTime?: boolean;
    showRepeat?: boolean;
    allowClear?: boolean;
    /** Offer "No date" even when none is set: Reschedule clears many Tasks at once. */
    alwaysClear?: boolean;
    /** A quick day (Today, Tomorrow…) applies and closes at once; the calendar still waits for Save. */
    quickApplies?: boolean;
    restoreFocus?: () => void;
  }
  let {
    open = $bindable(),
    value,
    today,
    now,
    weekStart,
    timeFormat,
    counts,
    onchange,
    onrange,
    title = 'Date',
    parse = simpleWhenParser,
    showTime = true,
    showRepeat = true,
    allowClear = true,
    alwaysClear = false,
    quickApplies = false,
    restoreFocus,
  }: Props = $props();

  /** The furthest the calendar goes: ten years of months. */
  const MAX_MONTHS = 120;
  const QUICK_ICONS = { today: CalendarCheck, tomorrow: Sun, weekend: Sofa, next_week: CalendarArrowUp, none: CircleSlash };
  const QUICK_TONES = { today: 'text-success', tomorrow: 'text-warning', weekend: 'text-hue-todo', next_week: 'text-hue-ai', none: 'text-muted' };

  let draft = $state<WhenValue>({ date: null, time: null, repeat: null });
  let hadDate = $state(false);
  /** No date was chosen on purpose: Reschedule's Save then clears instead of doing nothing. */
  let cleared = $state(false);
  let monthCount = $state(FIRST_MONTHS);
  let typing = $state(false);
  let typed = $state('');
  let bad = $state(false);
  let timeOpen = $state(false);
  let repeatOpen = $state(false);
  let customOpen = $state(false);
  let repeatRow = $state<HTMLElement | null>(null);
  let footerEl = $state<HTMLElement | null>(null);
  let body = $state<HTMLElement | null>(null);

  // Each opening starts from what is set (Today when nothing is) and a fresh calendar.
  $effect(() => {
    if (!open) return;
    untrack(() => {
      draft = openingDraft(value, today, alwaysClear);
      cleared = false;
      hadDate = value.date !== null;
      monthCount = FIRST_MONTHS;
      typing = false;
      typed = '';
      bad = false;
      timeOpen = repeatOpen = customOpen = false;
      // Fixed for this opening, so a Repeat set or cleared later does not move the sheet.
      openIndex = weekIndex;
    });
  });

  $effect(() => {
    if (!open) return;
    const r = countsRange(today, monthCount);
    onrange?.(r.from, r.to);
  });

  const months = $derived(endlessMonths(today, weekStart, monthCount));
  const lastDay = $derived(
    months.at(-1)?.weeks.flat().filter((d): d is string => d !== null).at(-1) ?? today,
  );
  const rings = $derived(
    draft.repeat && draft.date ? datesBetween(draft.repeat, draft.date, today, lastDay) : [],
  );
  const ringSet = $derived(new Set(rings));
  const quick = $derived(
    phoneQuickRows({ today, weekStart, picked: draft.date, hadDate, allowClear, alwaysClear }),
  );
  const info = $derived(infoLine(draft.date, today, draft.date ? (counts?.get(draft.date) ?? 0) : 0));
  const shown = $derived(typing ? typed : fieldText(draft, today, timeFormat, cleared));

  // The row the sheet opens through, as the pick and its rings stand; read once per opening.
  const weekIndex = $derived(
    openWeekIndex(
      months.flatMap((m) => m.weeks).map((w) => w.filter((d): d is string => d !== null)),
      rings,
    ),
  );
  let openIndex = $state(1);
  // The rows exist only after the first render; until then the sheet falls back to 75%. A new function
  // once they are laid out (and after the fonts settle) makes the sheet measure the real week again.
  let laidOut = $state(0);
  $effect(() => {
    if (!body || !footerEl) return;
    const frame = requestAnimationFrame(() => (laidOut += 1));
    void document.fonts?.ready.then(() => (laidOut += 1));
    return () => cancelAnimationFrame(frame);
  });
  const openHeight = $derived.by(() => {
    void laidOut;
    const index = openIndex;
    return (viewportH: number): number => {
      const row = body?.querySelectorAll<HTMLElement>('[data-week]')[index];
      const sheet = body?.closest('section');
      if (!row || !sheet) return 0.75 * viewportH;
      return dateOpenHeight({
        // The whole screen, not what is above a keyboard that is still on its way out.
        viewportH: window.innerHeight,
        rowBottom: row.getBoundingClientRect().bottom,
        panelTop: sheet.getBoundingClientRect().top,
        scrollTop: sheet.scrollTop,
        // The Sheet's sticky footer wrapper, which also holds the bottom safe-area padding.
        footerH: (footerEl?.parentElement ?? footerEl)?.offsetHeight ?? 0,
      });
    };
  });

  function pickDay(date: string | null) {
    if (date !== null && date < today) return;
    cleared = date === null;
    draft = date === null ? { date: null, time: null, repeat: null } : { ...draft, date };
    typing = false;
    bad = false;
  }

  // The reader may answer later (Todo asks Rust): only the answer for the text as it stands counts.
  let readSeq = 0;
  /** The reading in flight, which Save waits for. */
  let pending: Promise<void> = Promise.resolve();
  function read(text: string) {
    typed = text;
    bad = false;
    pending = readNow(text, ++readSeq);
  }
  async function readNow(text: string, mine: number) {
    if (!text.trim()) return;
    const answer: ParsedWhen | null = await Promise.resolve(parse(text, { today, now, weekStart })).catch(() => null);
    if (mine !== readSeq) return;
    if (!answer || (answer.date !== null && answer.date < today)) {
      bad = true;
      return;
    }
    cleared = false;
    draft = {
      ...draft,
      date: answer.date ?? draft.date ?? today,
      time: answer.time ?? draft.time,
    };
  }

  async function startTyping(e: FocusEvent) {
    typing = true;
    typed = pickText(draft, today, timeFormat);
    const field = e.currentTarget as HTMLInputElement;
    await tick();
    field.select();
  }

  function setRepeat(next: RepeatRule | null) {
    draft = { ...draft, date: draft.date ?? today, repeat: next };
  }

  function setTime(time: string | null) {
    draft = { ...draft, date: draft.date ?? today, time };
    timeOpen = false;
  }

  async function save() {
    // Text still being read counts; text that cannot be read is not saved over the old pick.
    await pending;
    if (bad) return;
    if (!savesPick(draft, alwaysClear, cleared)) {
      open = false;
      return;
    }
    const date = draft.date;
    onchange(date ? { date, time: draft.time, repeat: draft.repeat } : { date: null, time: null, repeat: null });
    open = false;
  }

  const card =
    'flex min-h-13 w-full cursor-pointer items-center gap-4 rounded-md border border-line px-4 text-left text-md shadow-card transition-colors duration-(--dur) ease-out active:bg-active';
</script>

<!-- A footer row: the whole card opens its choices; the chip's × is a button of its own on top of it. The ×
     takes no focus: it goes away with the chip, and the sheet would hand its focus to the date field. -->
{#snippet foot(a: {
  icon: typeof Clock;
  label: string;
  chip: string | null;
  open: () => void;
  clear: () => void;
  clearLabel: string;
  anchor?: boolean;
  /** Its menu is open: the row stays lit. */
  expanded?: boolean;
})}
  {@const Icon = a.icon}
  <div
    class="relative flex min-h-13 w-full items-center gap-4 rounded-md border border-line px-4 text-md shadow-card {a.expanded
      ? 'bg-active'
      : 'bg-surface-2'}"
  >
    <button
      {@attach (el) => {
        if (a.anchor) repeatRow = el;
      }}
      type="button"
      aria-label={a.chip ? `${a.label}: ${a.chip}. Change` : a.label}
      aria-haspopup={a.anchor ? 'menu' : undefined}
      aria-expanded={a.expanded}
      onclick={a.open}
      class="absolute inset-0 cursor-pointer rounded-md transition-colors duration-(--dur) ease-out active:bg-active"
    ></button>
    <Icon class="pointer-events-none relative size-5 shrink-0 {a.chip ? 'text-ink' : 'text-muted'}" />
    {#if a.chip}
      <span class="pointer-events-none relative inline-flex min-h-9.5 items-center rounded-md bg-active pl-3.5 text-base text-ink">
        {a.chip}
        <button
          type="button"
          aria-label={a.clearLabel}
          onpointerdown={(e) => e.preventDefault()}
          onclick={a.clear}
          class="pointer-events-auto grid size-9.5 cursor-pointer place-items-center rounded-full"
        >
          <X class="size-4" />
        </button>
      </span>
    {:else}
      <span class="pointer-events-none relative text-muted">{a.label}</span>
    {/if}
  </div>
{/snippet}

{#snippet footer()}
  <div bind:this={footerEl} class="bg-pop px-2 pt-1.5 pb-3">
    <div class="flex flex-col gap-0.5">
      {#if showTime}
        {@render foot({
          icon: Clock,
          label: 'Add time',
          chip: draft.time ? formatHm(draft.time, timeFormat) : null,
          open: () => (timeOpen = true),
          clear: () => (draft = { ...draft, time: null }),
          clearLabel: 'Remove the time',
        })}
      {/if}
      {#if showRepeat}
        {@render foot({
          icon: Repeat,
          label: 'Repeat',
          chip: draft.repeat && draft.date ? shortRepeatLabel(draft.repeat, draft.date) : null,
          open: () => (repeatOpen = true),
          clear: () => (draft = { ...draft, repeat: null }),
          clearLabel: 'Remove the repeat',
          anchor: true,
          expanded: repeatOpen,
        })}
      {/if}
    </div>
    <div class="flex justify-end pt-2">
      <button
        type="button"
        onclick={() => void save()}
        class="min-h-11 min-w-18 cursor-pointer rounded-md bg-hue-todo px-5 font-bold text-on-accent shadow-pop transition-transform duration-(--dur) ease-out active:scale-[0.96]"
      >
        Save
      </button>
    </div>
  </div>
{/snippet}

<Sheet {open} {title} bare pinGrip {openHeight} {restoreFocus} onclose={() => (open = false)} footer={footer}>
  <div bind:this={body} class="flex flex-col px-0 pt-5">
    <SheetHeading class="px-4">{title}</SheetHeading>

    <div
      class="mx-2 mb-2 flex min-h-14 items-center gap-3.5 rounded-full bg-active px-[18px] focus-within:shadow-[0_0_0_3px_var(--ring)]
        {bad ? 'shadow-[inset_0_0_0_1.5px_var(--warning)]' : ''}"
    >
      <Calendar class="size-5 shrink-0 text-muted" />
      <input
        data-bare
        type="text"
        value={shown}
        onfocus={startTyping}
        oninput={(e) => read(e.currentTarget.value)}
        onblur={() => {
          // Unreadable text stays on show, with its warning, until it is fixed.
          if (!bad) typing = false;
        }}
        onkeydown={(e) => e.key === 'Enter' && !e.isComposing && e.currentTarget.blur()}
        aria-label="Date"
        placeholder="Type a date: tomorrow, fri, 15 jan"
        autocomplete="off"
        autocapitalize="off"
        spellcheck="false"
        class="selectable h-14 min-w-0 flex-1 bg-transparent text-md text-ink outline-none placeholder:text-muted"
      />
    </div>

    <div class="flex flex-col gap-0.5 px-2">
      {#each quick as q (q.key)}
        {@const Icon = QUICK_ICONS[q.key]}
        <button
          type="button"
          onclick={() => {
            pickDay(q.date);
            if (appliesAtOnce(quickApplies, q)) void save();
          }}
          aria-pressed={q.key === 'none' ? cleared : undefined}
          class="{card} font-semibold {q.key === 'none' && cleared ? 'bg-active' : 'bg-surface-2'}"
        >
          <Icon class="size-6 shrink-0 {QUICK_TONES[q.key]}" />
          <span>{q.label}</span>
          {#if q.hint}<em class="ml-auto text-base font-normal text-muted not-italic">{q.hint}</em>{/if}
        </button>
      {/each}
    </div>

    <WhenCalendar
      {months}
      {today}
      {weekStart}
      picked={draft.date}
      rings={ringSet}
      {counts}
      {info}
      onpick={pickDay}
      onmore={() => monthCount < MAX_MONTHS && (monthCount += 1)}
    />
  </div>
</Sheet>

<WhenTimeSheet open={timeOpen} time={draft.time} {timeFormat} onpick={setTime} onclose={() => (timeOpen = false)} />
<WhenRepeatMenu
  bind:open={repeatOpen}
  anchor={repeatRow}
  date={draft.date ?? today}
  rule={draft.repeat ?? null}
  onpick={setRepeat}
  oncustom={() => (customOpen = true)}
/>
<Sheet open={customOpen} title="Repeat" bare onclose={() => (customOpen = false)}>
  <div class="px-2 pt-5 pb-3" style="--wp-hue: var(--hue-todo)">
    <SheetHeading>Repeat</SheetHeading>
    <div class="relative h-[min(24rem,60dvh)]">
      <WhenRepeatPanel
        rule={draft.repeat ?? null}
        date={draft.date ?? today}
        {today}
        onchange={setRepeat}
        onclose={() => (customOpen = false)}
      />
    </div>
  </div>
</Sheet>
