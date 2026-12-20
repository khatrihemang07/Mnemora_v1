<!--
  EntryComposer: the writing box, with no idea where it sits (the Journal's dock, the New entry sheet).
  The first visible character creates the Entry; later typing autosaves after a pause. Finishing
  (Enter, ⌘/Ctrl+Enter or the check; Shift+Enter is a new line, and on a phone Return is too) clears
  the box and calls `onfinished(id, date)`: the Entry's id (null when a cleared Entry was discarded
  with an Undo) and the Page it went to. Clearing the text and finishing (any way, including
  clicking away or leaving) discards the Entry; while the box keeps focus, empty text just waits.
  A failed save keeps the text and shows a banner; the next edit retries. The date chip puts the
  Entry on any other Page, past or future (`date`, null is Today; reset to Today on finish).
  Esc finishes and blurs unless the host gives `onescape`. Hiding the window only saves; closing it
  is a finish. Hosts read `text`, `error`, `focused` and `dateOpen` through bindings, and call
  `focus()`, `blur()`, `finish()`, `hasText()` through `bind:this`. Leaving (unmount) finishes what
  was written, then calls `onleave`.
-->
<script lang="ts">
  import { onDestroy, onMount, untrack } from 'svelte';
  import CalendarDays from '~icons/lucide/calendar-days';
  import Check from '~icons/lucide/check';
  import { setTimer } from '../../lib/timing';
  import { notifyUndo } from '../../lib/ui/toast';
  import Chip from '../../lib/ui/Chip.svelte';
  import DatePicker from '../../lib/ui/DatePicker.svelte';
  import ErrorBanner from '../../lib/ui/ErrorBanner.svelte';
  import IconButton from '../../lib/ui/IconButton.svelte';
  import MarkdownEditor from '../../lib/ui/MarkdownEditor.svelte';
  import type { WeekStart } from '../../lib/ui/calendar';
  import { viewport } from '../../lib/viewport.svelte';
  import { dayHue } from '../../lib/time/day-heading';
  import type { SlashValues } from '../../lib/ui/markdown/slash';
  import { Composer } from './composer';
  import { chipLabel, localDateString } from './dates';
  import { useMarkedDays } from './marked-days.svelte';
  import {
    createEntry,
    deleteEntry,
    deviceWrittenWhere,
    invalidateJournal,
    moveEntry,
    restoreEntry,
    updateEntry,
  } from './queries';

  type Editor = ReturnType<typeof MarkdownEditor>;

  let {
    today,
    weekStart,
    date = $bindable(null),
    text = $bindable(''),
    error = $bindable(null),
    focused = $bindable(false),
    dateOpen = $bindable(false),
    autofocus = false,
    refocus = true,
    spellcheck = true,
    slashValues,
    oncreate,
    oninput,
    onfocuschange,
    onfinished,
    onescape,
    onleave,
    onkeydowncapture,
  }: {
    today: string;
    weekStart: WeekStart;
    /** The date chip's choice; null is Today. */
    date?: string | null;
    text?: string;
    error?: unknown;
    focused?: boolean;
    dateOpen?: boolean;
    /** Take focus once the editor has loaded. */
    autofocus?: boolean;
    /** Give the editor focus back after Enter or the check (a desktop only). */
    refocus?: boolean;
    spellcheck?: boolean;
    slashValues?: () => SlashValues;
    /** The Entry was created (the first visible character). */
    oncreate?: (id: string) => void;
    /** The text changed (every keystroke). */
    oninput?: (text: string) => void;
    /** Focus moved; `editor` is this box's editor, for a host that tracks the active one. */
    onfocuschange?: (focused: boolean, editor: Editor | null) => void;
    /** A finish completed and the box is clear; awaited before focus returns. */
    onfinished?: (id: string | null, date: string) => void | Promise<void>;
    /** Esc; without it Esc finishes and blurs. */
    onescape?: () => void;
    /** After the box was destroyed with text (or a cleared Entry) that got finished. */
    onleave?: () => void | Promise<void>;
    /** Capture-phase keydown on the box (↑ in an empty box leaves for the feed). */
    onkeydowncapture?: (e: KeyboardEvent) => void;
  } = $props();

  let editor = $state<Editor | null>(null);
  let dateChip = $state<HTMLButtonElement | null>(null);
  const pageDate = $derived(date ?? today);

  const composer = new Composer({
    create: async (body, sessionId, chosen) => {
      const now = new Date();
      const entry = await createEntry(
        chosen ?? localDateString(now),
        body,
        deviceWrittenWhere(now),
        sessionId,
      );
      error = null;
      oncreate?.(entry.id);
      return entry;
    },
    update: async (id, body, sessionId) => {
      const entry = await updateEntry(id, body, sessionId);
      error = null;
      return entry;
    },
    move: async (id, to) => {
      const entry = await moveEntry(id, to);
      error = null;
      return entry;
    },
    discard: async (id) => {
      await deleteEntry(id);
      notifyUndo('Entry discarded', () => {
        void restoreEntry(id, true).then(invalidateJournal);
      });
    },
    setTimer,
    newSessionId: () => crypto.randomUUID(),
    onError: (e) => {
      error = e;
    },
  });

  // The chip is the one source of the date; the composer follows it (and moves an Entry already made).
  $effect(() => composer.setPageDate(date));

  export const focus = () => editor?.focus();
  export const blur = () => editor?.blur();
  /** Whether the caret is on the box's first line, where ↑ leaves for the feed. */
  export const caretOnFirstLine = () => editor?.caretOnFirstLine() ?? false;
  /** Whether anything but blanks is written. */
  export const hasText = () => text.trim() !== '';

  /** Finishes, or discards a cleared Entry. `refocus` is off when focus is leaving on purpose. */
  export async function finish(returnFocus = true) {
    if (!(await composer.finish())) return;
    const id = composer.lastFinishedId;
    const finishedOn = pageDate;
    text = '';
    error = null;
    date = null;
    await onfinished?.(id, finishedOn);
    if (returnFocus && refocus && !viewport.isPhone) editor?.focus();
  }

  /** Esc saves and clears the box like Enter, then leaves the editor (Enter keeps focus). */
  async function escape() {
    await finish(false);
    editor?.blur();
  }

  /** Blur and closing: a cleared Entry is discarded, any other text is only saved. */
  async function settle() {
    if (composer.cleared) await finish(false);
    else await composer.saveNow();
  }

  onMount(() => {
    if (autofocus) editor?.focus();
    // Hiding (switching apps) only saves: the box may still have focus, so a blank one waits.
    // Closing is a finish, best effort: a blank box discards, anything else saves.
    const hidden = () => {
      if (document.visibilityState === 'hidden') void composer.saveNow();
    };
    const leaving = () => void settle();
    document.addEventListener('visibilitychange', hidden);
    window.addEventListener('pagehide', leaving);
    window.addEventListener('beforeunload', leaving);
    return () => {
      document.removeEventListener('visibilitychange', hidden);
      window.removeEventListener('pagehide', leaving);
      window.removeEventListener('beforeunload', leaving);
    };
  });

  // Leaving mid-sentence still saves it; leaving it cleared discards the Entry.
  onDestroy(() => {
    if (composer.text.trim() || composer.cleared) {
      void composer.finish().then(() => onleave?.());
    }
  });

  // The picker's coral dots: days that already have Entries.
  let pickerMonth = $state(untrack(() => today).slice(0, 7));
  const pickerDays = useMarkedDays(() => ({ month: pickerMonth, open: dateOpen }));
</script>

{#if error !== null}
  <div class="mb-2">
    <ErrorBanner
      {error}
      message="Couldn't save this entry. Your text is safe here."
      onretry={() => void composer.saveNow()}
    />
  </div>
{/if}
<div
  class="flex items-end gap-2 rounded-md border border-line bg-surface p-2 shadow-card
    transition-colors duration-(--dur) ease-out focus-within:border-accent"
  {onkeydowncapture}
>
  <Chip
    bind:ref={dateChip}
    icon={CalendarDays}
    tone="warm"
    hue={dayHue(pageDate, today)}
    class="h-[2.15rem] self-start"
    aria-label="Entry date: {chipLabel(pageDate, today)}. Choose another date"
    aria-haspopup="dialog"
    aria-expanded={dateOpen}
    onclick={() => (dateOpen = !dateOpen)}
  >
    {#if dayHue(pageDate, today) === '--hue-journal'}{chipLabel(pageDate, today)}{/if}
  </Chip>
  <MarkdownEditor
    bind:this={editor}
    value={text}
    onchange={(t) => {
      text = t;
      oninput?.(t);
      composer.input(t);
    }}
    onfinish={() => void finish()}
    onescape={() => (onescape ? onescape() : void escape())}
    onfocuschange={(f) => {
      focused = f;
      onfocuschange?.(f, editor);
      if (!f) void settle();
    }}
    label="Write a Journal Entry"
    placeholder="Write…"
    {spellcheck}
    {slashValues}
    maxHeight="12rem"
    edgeCover={{}}
    bare
    class="min-h-8 flex-1 px-1 py-1"
  />
  <IconButton
    icon={Check}
    label="Finish Entry"
    shortcut="↵"
    tooltipSide="top"
    onpointerdown={(e) => e.preventDefault()}
    onclick={() => void finish()}
  />
</div>
<DatePicker
  bind:open={dateOpen}
  anchor={dateChip}
  title="Write on this date"
  {today}
  {weekStart}
  value={pageDate}
  marked={pickerDays.marked}
  onmonthchange={(m) => (pickerMonth = m)}
  hue="--hue-journal"
  onpick={(picked) => {
    date = picked;
    editor?.focus();
  }}
  restoreFocus={() => editor?.focus()}
/>
