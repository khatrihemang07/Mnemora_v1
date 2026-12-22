<!--
  WhenPicker: choose a Due date and time. A popover next to `anchor` on desktop, the Date sheet
  (WhenSheet) on a phone. The popover is one column about 250px wide that stays inside the window:
  a "Type a date" field, opened holding the current date, selected (`parse` reads what is typed; the
  default is small, a fuller reader plugs in), the quick days with their weekday (Today, Tomorrow,
  This weekend, Next week, No date; "Later this week" takes Tomorrow's place once Tomorrow is the
  date), one month that scrolls on to later ones (`WhenMonths`), then full-width Time and Repeat
  rows, whose panels float over the days. Picking a day sets it and closes (keeping the Repeat);
  a time or a Repeat stays open. ↵ on the untouched date only closes. Controlled: `value` is what is
  set now, `onchange` gets the next value, and a time with no date is left for the caller's rules to
  date (a Repeat with no date too: the caller dates it to the first matching day).
  `counts` holds open Tasks per day for the months drawn, which `onrange` asks for. Dates are
  `YYYY-MM-DD`, times `HH:MM`. `showTime={false}`, `showRepeat={false}` and `allowClear={false}` serve
  a date-only pick. `hue` is a Module hue token name.
-->
<script lang="ts">
  import { tick, untrack } from 'svelte';
  import CalendarArrowUp from '~icons/lucide/calendar-arrow-up';
  import CalendarCheck from '~icons/lucide/calendar-check';
  import CalendarRange from '~icons/lucide/calendar-range';
  import CircleSlash from '~icons/lucide/circle-slash';
  import Clock from '~icons/lucide/clock';
  import Repeat from '~icons/lucide/repeat';
  import Sofa from '~icons/lucide/sofa';
  import Sun from '~icons/lucide/sun';
  import X from '~icons/lucide/x';
  import type { TimeFormat } from '../time/format';
  import { viewport } from '../viewport.svelte';
  import { addDays, type WeekStart } from './calendar';
  import IconButton from './IconButton.svelte';
  import Popover from './Popover.svelte';
  import { type ParsedWhen, simpleWhenParser, type WhenParser } from './when-parse';
  import { dayText, popoverQuickDays } from './when-grid';
  import { formatHm, timeSuggestions } from './when-time';
  import { type RepeatRule, repeatLabel } from './when-repeat';
  import { dayMonth } from './when-sheet';
  import WhenMonths from './WhenMonths.svelte';
  import WhenRepeatPanel from './WhenRepeatPanel.svelte';
  import WhenSheet from './WhenSheet.svelte';

  export interface WhenValue {
    /** `YYYY-MM-DD`, or null for no date. */
    date: string | null;
    /** `HH:MM`, or null for no time. */
    time: string | null;
    /** The Repeat, or null for none. Left out where Repeat is not offered. */
    repeat?: RepeatRule | null;
  }

  interface Props {
    open: boolean;
    /** The button the popover hangs off (desktop). */
    anchor: HTMLElement | null;
    value: WhenValue;
    /** Today, `YYYY-MM-DD`. */
    today: string;
    /** The time of day, `HH:MM`. */
    now: string;
    weekStart: WeekStart;
    timeFormat: TimeFormat;
    /** Open Tasks per day, for the dots. Days not in it have none. */
    counts?: ReadonlyMap<string, number>;
    onchange: (next: WhenValue) => void;
    /** The first and last day on show changed: load `counts` for them. */
    onrange?: (from: string, to: string) => void;
    title?: string;
    parse?: WhenParser;
    showTime?: boolean;
    showRepeat?: boolean;
    allowClear?: boolean;
    /** Offer "No date" on the phone sheet even when none is set (Reschedule). */
    alwaysClear?: boolean;
    /**
     * The pick that ends it, after `onchange`: a day or typed words, or Save on the phone. A Time or
     * Repeat pick only calls `onchange`, so a caller that moves many Tasks can wait for this.
     */
    ondone?: (next: WhenValue) => void;
    /** On a phone a quick day applies and closes at once, as on a desktop (Next's Reschedule). */
    quickApplies?: boolean;
    hue?: string;
    restoreFocus?: () => void;
  }
  let {
    open = $bindable(),
    anchor,
    value,
    today,
    now,
    weekStart,
    timeFormat,
    counts,
    onchange,
    onrange,
    title = 'When',
    parse = simpleWhenParser,
    showTime = true,
    showRepeat = true,
    allowClear = true,
    alwaysClear = false,
    ondone,
    quickApplies = false,
    hue = '--hue-todo',
    restoreFocus,
  }: Props = $props();

  let typed = $state('');
  /** What the field opened holding: the current date. */
  let prefill = $state('');
  let panel = $state<'time' | 'repeat' | null>(null);
  let timeText = $state('');
  let timeBad = $state(false);
  let root = $state<HTMLElement | null>(null);

  const quick = $derived(popoverQuickDays(today, weekStart, value.date));
  // The reader may be asynchronous (Todo asks Rust): `reading` follows the text, and the message
  // "Not understood" waits until the answer for this very text is in.
  let reading = $state<ParsedWhen | null>(null);
  let readFor = $state('');
  let readSeq = 0;
  $effect(() => {
    // The date the field opened with is what is set, not something typed.
    const text = typed === prefill ? '' : typed;
    const mine = ++readSeq;
    if (!text.trim()) {
      [reading, readFor] = [null, text];
      return;
    }
    const answer = parse(text, { today, now, weekStart });
    if (!(answer instanceof Promise)) {
      [reading, readFor] = [answer, text];
      return;
    }
    answer
      .then((r) => mine === readSeq && ([reading, readFor] = [r, text]))
      .catch(() => mine === readSeq && ([reading, readFor] = [null, text]));
  });
  const suggestions = $derived(timeSuggestions(timeText));
  const repeat = $derived(value.repeat ?? null);
  // Each opening holds the set date, ready to type over.
  $effect(() => {
    if (!open) return;
    untrack(() => {
      prefill = value.date ? dayMonth(value.date, today) : '';
      typed = prefill;
      timeText = '';
      timeBad = false;
      panel = null;
    });
  });

  /** The label for a value: "Tomorrow · 9:00", "Fri 23 Oct", "9:00" or "No date". */
  function summarise(v: WhenValue): string {
    const time = v.time ? formatHm(v.time, timeFormat) : null;
    if (!v.date) return time ?? 'No date';
    const day =
      v.date === today
        ? 'Today'
        : v.date === addDays(today, 1)
          ? 'Tomorrow'
          : dayText(v.date, today);
    return time ? `${day} · ${time}` : day;
  }

  /** A pick that ends the picker. */
  function done(next: WhenValue) {
    onchange(next);
    ondone?.(next);
  }

  function pickDay(date: string | null) {
    if (date !== null && date < today) return;
    // A date keeps the time already set; no date takes the time with it.
    done(
      date === null
        ? { date: null, time: null, repeat: null }
        : { date, time: value.time, repeat },
    );
    open = false;
  }

  async function applyTyped() {
    // Untouched, ↵ must not read the date back: a past one would be read as next year's.
    if (typed === prefill && prefill) {
      open = false;
      return;
    }
    const read: ParsedWhen | null = typed.trim()
      ? await Promise.resolve(parse(typed, { today, now, weekStart })).catch(() => null)
      : null;
    if (!read) return;
    done({
      date: read.date ?? value.date,
      time: read.time ?? (read.date ? value.time : null),
      repeat,
    });
    open = false;
  }

  function onTypeKey(e: KeyboardEvent) {
    if (e.isComposing || e.key !== 'Enter') return;
    e.preventDefault();
    void applyTyped();
  }

  async function openTime() {
    panel = 'time';
    timeText = '';
    timeBad = false;
    await tick();
    root?.querySelector<HTMLInputElement>('[data-when-time]')?.focus();
  }

  async function closePanel(chip: string) {
    panel = null;
    await tick();
    root?.querySelector<HTMLElement>(chip)?.focus();
  }

  const closeTime = () => closePanel('[data-when-time-chip]');

  function setTime(time: string | null) {
    onchange({ date: value.date, time, repeat });
    void closePanel('[data-when-time-chip]');
  }

  async function openRepeat() {
    panel = 'repeat';
    await tick();
    root
      ?.querySelector<HTMLElement>('[data-when-repeat] [aria-pressed="true"], [data-when-repeat] button')
      ?.focus();
  }

  function setRepeat(next: RepeatRule | null) {
    onchange({ date: value.date, time: value.time, repeat: next });
  }

  function onTimeKey(e: KeyboardEvent) {
    if (e.isComposing) return;
    if (e.key === 'Enter') {
      e.preventDefault();
      const first = suggestions[0];
      if (first) setTime(first);
      else timeBad = timeText.trim() !== '';
    }
  }

  /** Esc closes a panel first; only a second Esc leaves the picker. */
  function guardEscape(): boolean {
    if (panel === null) return false;
    void closePanel(panel === 'time' ? '[data-when-time-chip]' : '[data-when-repeat-chip]');
    return true;
  }

  // By key, so the icons stay put when the picked day leaves the list.
  const QUICK_LOOK = {
    today: { icon: CalendarCheck, tone: 'text-success' },
    tomorrow: { icon: Sun, tone: 'text-warning' },
    later: { icon: CalendarRange, tone: 'text-accent' },
    weekend: { icon: Sofa, tone: 'text-accent' },
    next_week: { icon: CalendarArrowUp, tone: 'text-hue-ai' },
  };
  const quickRow =
    'grid h-7 flex-none cursor-pointer grid-cols-[18px_1fr_auto] items-center gap-2 rounded-sm px-2 text-left text-xs font-medium transition-colors duration-(--dur) ease-out hover:bg-hover';
  const fullRow =
    'flex h-7 w-full cursor-pointer items-center justify-center gap-1.5 rounded-sm border px-2 text-xs font-medium transition-colors duration-(--dur) ease-out';
  const rowLook = (set: boolean) =>
    set
      ? 'border-transparent bg-[color-mix(in_oklch,var(--wp-hue)_14%,transparent)] text-(--wp-hue)'
      : 'border-line-strong text-muted hover:bg-hover';
</script>

{#snippet body()}
  <div
    bind:this={root}
    class="flex min-h-0 w-62 flex-1 flex-col overflow-hidden text-ink"
    style="--wp-hue: var({hue})"
  >
    <div class="flex flex-none items-center gap-2 border-b border-hairline px-3 py-2">
      <input
        data-when-type
        data-bare
        type="text"
        bind:value={typed}
        onkeydown={onTypeKey}
        onfocus={(e) => e.currentTarget.value === prefill && e.currentTarget.select()}
        aria-label="Type a date"
        placeholder="Type a date: fri, in 3 days"
        autocomplete="off"
        spellcheck="false"
        class="selectable min-w-0 flex-1 bg-transparent text-sm text-ink outline-none placeholder:text-faint"
      />
      {#if reading}
        <span class="shrink-0 text-xs font-semibold text-(--wp-hue)" aria-live="polite">
          {summarise({ date: reading.date, time: reading.time })} ↵
        </span>
      {:else if typed.trim() && typed !== prefill && readFor === typed}
        <span class="shrink-0 text-xs text-faint" aria-live="polite">Not understood</span>
      {/if}
    </div>

    <!-- Only this part gives way in a short window, the months first: Time and Repeat stay in view.
         It scrolls with no scrollbar, for the reason `WhenMonths` has none. -->
    <div class="relative flex min-h-0 flex-auto flex-col">
     <div class="flex min-h-0 flex-auto flex-col overflow-y-auto [scrollbar-width:none]! [&::-webkit-scrollbar]:hidden">
      <!-- Hidden (not removed) while a panel floats over them: their edges must not peek out beside it. -->
      <div class="flex flex-none flex-col border-b border-hairline p-1 {panel ? 'invisible' : ''}">
        {#each quick as q (q.key)}
          {@const Icon = QUICK_LOOK[q.key].icon}
          <button type="button" onclick={() => pickDay(q.date)} class={quickRow}>
            <Icon class="size-3.5 {QUICK_LOOK[q.key].tone}" />
            <span class="whitespace-nowrap">{q.label}</span>
            <small class="text-2xs font-normal text-faint">{q.hint}</small>
          </button>
        {/each}
        {#if allowClear}
          <button
            type="button"
            onclick={() => pickDay(null)}
            aria-pressed={!alwaysClear && value.date === null && value.time === null}
            class="{quickRow} {!alwaysClear && value.date === null && value.time === null ? 'bg-active' : ''}"
          >
            <CircleSlash class="size-3.5 text-faint" />
            <span>No date</span>
          </button>
        {/if}
      </div>

      <div class="flex flex-auto flex-col {panel ? 'invisible' : ''}">
        <WhenMonths
          {today}
          {weekStart}
          picked={value.date}
          {repeat}
          {counts}
          onpick={pickDay}
          {onrange}
        />
      </div>
     </div>

      {#if panel === 'time'}
        <div class="absolute inset-x-1.5 inset-y-1 z-10 flex flex-col overflow-hidden rounded-md border border-line-strong bg-pop shadow-pop">
          <div class="flex items-center gap-1 border-b border-line py-1 pr-1 pl-3">
            <b class="flex flex-1 items-center gap-1.5 text-xs font-semibold"><Clock class="size-3.5" />Time</b>
            {#if value.time}
              <button
                type="button"
                onclick={() => setTime(null)}
                class="cursor-pointer rounded-sm px-1.5 py-0.5 text-xs font-semibold text-muted hover:bg-hover hover:text-danger"
              >
                Remove
              </button>
            {/if}
            <IconButton icon={X} label="Close" size="sm" onclick={() => void closeTime()} />
          </div>
          <input
            data-when-time
            data-bare
            type="text"
            bind:value={timeText}
            oninput={() => (timeBad = false)}
            onkeydown={onTimeKey}
            aria-label="Type a time"
            placeholder="Type a time: 9, 930p, 21:30"
            autocomplete="off"
            spellcheck="false"
            class="selectable border-b border-line bg-transparent px-3 py-2 text-sm text-ink outline-none placeholder:text-faint"
          />
          <div class="flex flex-col overflow-y-auto p-1" role="listbox" aria-label="Matching times">
            {#each suggestions as s, i (s)}
              <button
                type="button"
                role="option"
                aria-selected={i === 0}
                onclick={() => setTime(s)}
                class="flex cursor-pointer items-center gap-2 rounded-sm px-2.5 py-1.5 text-left text-sm hover:bg-hover {i === 0 ? 'bg-active' : ''}"
              >
                <Clock class="size-3.5 text-faint" />{formatHm(s, timeFormat)}
              </button>
            {/each}
            {#if timeBad || (timeText.trim() && suggestions.length === 0)}
              <p class="px-2.5 py-1.5 text-xs text-faint">Not a time we can read</p>
            {/if}
          </div>
        </div>
      {:else if panel === 'repeat'}
        <WhenRepeatPanel
          rule={repeat}
          date={value.date ?? today}
          single
          {today}
          onchange={setRepeat}
          onclose={() => void closePanel('[data-when-repeat-chip]')}
        />
      {/if}
    </div>

    <!-- Heard, not seen: a Time or Repeat pick keeps the popover open, so say what is set now. -->
    <span class="sr-only" aria-live="polite">{summarise(value)}{repeat ? `, ${repeatLabel(repeat)}` : ''}</span>

    {#if showTime || showRepeat}
      <div class="flex flex-none flex-col gap-1.5 border-t border-hairline p-2">
        {#if showTime}
          <button
            type="button"
            data-when-time-chip
            onclick={() => (panel === 'time' ? void closeTime() : void openTime())}
            aria-expanded={panel === 'time'}
            class="{fullRow} {rowLook(value.time !== null)} {panel === 'time' ? 'shadow-[0_0_0_2px_var(--ring)]' : ''}"
          >
            <Clock class="size-3.5" />
            {value.time ? formatHm(value.time, timeFormat) : 'Time'}
          </button>
        {/if}
        {#if showRepeat}
          <button
            type="button"
            data-when-repeat-chip
            onclick={() => (panel === 'repeat' ? void closePanel('[data-when-repeat-chip]') : void openRepeat())}
            aria-expanded={panel === 'repeat'}
            title={repeat ? repeatLabel(repeat) : 'Repeat'}
            class="{fullRow} {rowLook(repeat !== null)} {panel === 'repeat' ? 'shadow-[0_0_0_2px_var(--ring)]' : ''}"
          >
            <Repeat class="size-3.5 shrink-0" />
            <span class="truncate">{repeat ? repeatLabel(repeat) : 'Repeat'}</span>
          </button>
        {/if}
      </div>
    {/if}
  </div>
{/snippet}

{#if viewport.isPhone}
  <WhenSheet
    bind:open
    {value}
    {today}
    {now}
    {weekStart}
    {timeFormat}
    {counts}
    onchange={done}
    {onrange}
    {parse}
    {showTime}
    {showRepeat}
    {allowClear}
    {alwaysClear}
    {quickApplies}
    {restoreFocus}
  />
{:else}
  <Popover
    bind:open
    {anchor}
    label={title}
    focus="[data-when-type]"
    bare
    capHeight
    {restoreFocus}
    {guardEscape}
  >
    {@render body()}
  </Popover>
{/if}
