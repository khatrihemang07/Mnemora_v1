<!--
  EntryEditor: an Entry open for editing in place, inside its row. Autosaves 600ms after the last
  keystroke (and on blur, when the window is hidden or closed, and when leaving), silently. A failed
  save keeps the text and shows a banner; the next edit retries. Finishes on Esc, Enter or
  ⌘/Ctrl+Enter (Shift+Enter is a new line; on a phone Return is too), a click outside, Done, or Back
  on a phone; on desktop the keyboard ways (Esc, Enter, ⌘/Ctrl+Enter, Done)
  leave the Entry focused so ↑ ↓ carry on from it. The bottom bar holds a date chip (the Entry's Page; it
  opens the DatePicker to move the Entry, which stays open) and Done. Finishing with all text
  cleared keeps the previous text and says so. The Entry's files show under the text, as in the row, with a ✕ each, and the
  paperclip, a paste or a drop adds more; files added or taken off apply when the edit is finished (Done),
  in one save with the text.
-->
<script lang="ts">
  import { onDestroy, onMount, tick, untrack } from 'svelte';
  import CalendarDays from '~icons/lucide/calendar-days';
  import type { Attachment, Entry } from '../../lib/ipc/bindings';
  import { IpcError } from '../../lib/ipc/unwrap';
  import { blockNavigation, interceptBack } from '../../lib/router';
  import { takesFiles } from '../../lib/attachments/dnd';
  import { PendingFiles as PendingState } from '../../lib/attachments/pending.svelte';
  import { editingHold, WHOLE } from '../../lib/editing-hold';
  import { setTimer } from '../../lib/timing';
  import AttachButton from '../../lib/ui/AttachButton.svelte';
  import AttachmentStrip from '../../lib/ui/AttachmentStrip.svelte';
  import Button from '../../lib/ui/Button.svelte';
  import Chip from '../../lib/ui/Chip.svelte';
  import DatePicker from '../../lib/ui/DatePicker.svelte';
  import ErrorBanner from '../../lib/ui/ErrorBanner.svelte';
  import MarkdownEditor from '../../lib/ui/MarkdownEditor.svelte';
  import PendingFiles from '../../lib/ui/PendingFiles.svelte';
  import { notify, notifyError } from '../../lib/ui/toast';
  import { viewport } from '../../lib/viewport.svelte';
  import { chipLabel } from './dates';
  import { FEED_FADE_PX } from './feed-layout';
  import { moveEditedEntry } from './entry-actions';
  import { EntryEditing } from './entry-editing';
  import { journalLeaveGuard, useEditing } from './editing.svelte';
  import { useFocus } from './focus.svelte';
  import { useNav } from './navigation.svelte';
  import { useMarkedDays } from './marked-days.svelte';
  import { invalidateJournal, patchEntry, updateEntry, updateEntryWithFiles } from './queries';

  let { entry }: { entry: Entry } = $props();

  const editing = useEditing();
  const nav = useNav();
  const focus = useFocus();
  // The session starts from the Entry as it was opened; saves patch the feed copy underneath.
  const start = untrack(() => ({ id: entry.id, body: entry.body }));
  const session = new EntryEditing<Entry>(
    {
      update: updateEntry,
      setTimer,
      onSaved: (saved) => {
        error = null;
        patchEntry(saved);
      },
      onError: (e) => {
        error = e;
      },
    },
    start.id,
    start.body,
    crypto.randomUUID(),
  );

  // Changes other devices make to this Entry wait while it is open (Rust merges them when we let go).
  const hold = editingHold('journal_entry', start.id);
  hold.take(WHOLE);

  let text = $state(start.body);
  let error = $state<unknown>(null);
  let card = $state<HTMLDivElement | null>(null);
  let editor = $state<ReturnType<typeof MarkdownEditor> | null>(null);
  let closing: Promise<boolean> | null = null;
  let dateOpen = $state(false);
  let dateChip = $state<HTMLButtonElement | null>(null);

  /** Files added while editing wait here, and files taken off wait in `removed`: both apply when it is finished. */
  const pending = new PendingState();
  let removed = $state<ReadonlySet<string>>(new Set());
  const takeOff = (file: Attachment) => (removed = new Set([...removed, file.id]));

  /** Saves the file changes with the text, in one step. False (the editor stays open) when refused. */
  async function applyFiles(): Promise<boolean> {
    await pending.settled();
    const add = pending.ready;
    if (add.length === 0 && removed.size === 0) return true;
    try {
      const text = session.text.trim() ? session.text : entry.body;
      patchEntry(await updateEntryWithFiles(start.id, text, session.sessionId, add, [...removed]));
      pending.clear();
      removed = new Set();
      return true;
    } catch (e) {
      notifyError(e instanceof IpcError ? e.message : "Couldn't save the files");
      return false;
    }
  }

  /** Saves and closes. Stays open, with the banner, when the text could not be saved. */
  function finish(): Promise<boolean> {
    closing ??= (async () => {
      const saved = (await session.flush()) && (await applyFiles());
      if (saved) {
        if (session.blankKept) notify("Empty entries aren't saved. Kept the previous text.");
        editing.close();
        // After the last save, so the text we wrote is judged against what came in meanwhile.
        await hold.releaseAll();
        void invalidateJournal();
      }
      return saved;
    })().finally(() => {
      closing = null;
    });
    return closing;
  }

  /** Finishes from the keyboard or Done: the Entry's row takes the focus back (desktop). */
  async function finishAndFocus() {
    if (!(await finish()) || viewport.isPhone) return;
    await tick();
    await focus.reveal?.(entry.id);
  }

  onMount(() => {
    editing.finisher = finish;
    editing.abandon = () => session.abandon();
    editor?.focus();

    const outside = (e: PointerEvent) => {
      const target = e.target as Element | null;
      if (!target || card?.contains(target) || target.closest('[data-editor-popup]')) return;
      void finish();
    };
    const hidden = () => {
      if (document.visibilityState === 'hidden') void session.flush();
    };
    const leaving = () => void session.flush();
    document.addEventListener('pointerdown', outside, true);
    document.addEventListener('visibilitychange', hidden);
    window.addEventListener('pagehide', leaving);
    window.addEventListener('beforeunload', leaving);
    return () => {
      document.removeEventListener('pointerdown', outside, true);
      document.removeEventListener('visibilitychange', hidden);
      window.removeEventListener('pagehide', leaving);
      window.removeEventListener('beforeunload', leaving);
    };
  });

  // Leaving the Journal mid-edit still saves.
  onDestroy(() => {
    void session.flush().then(() => hold.releaseAll());
    if (editing.finisher === finish) editing.finisher = null;
    if (editing.active === editor) editing.active = null;
  });

  // Text that failed to save is the one thing worth asking about before leaving.
  $effect(() => {
    if (error === null) return;
    return blockNavigation(() => journalLeaveGuard.ask());
  });

  // On a phone, Back finishes the edit instead of leaving the Journal.
  $effect(() => {
    if (!viewport.isPhone) return;
    return interceptBack(() => void finish());
  });

  // The picker's coral dots: days that already have Entries.
  let pickerMonth = $state(nav.today.slice(0, 7));
  const pickerDays = useMarkedDays(() => ({ month: pickerMonth, open: dateOpen }));
</script>

<div bind:this={card} use:takesFiles={() => pending} class="min-w-0 data-dropping:outline-2 data-dropping:outline-accent">
  <MarkdownEditor
    bind:this={editor}
    value={text}
    onchange={(t) => {
      text = t;
      session.input(t);
    }}
    onfinish={() => void finishAndFocus()}
    onfocuschange={(focused) => {
      if (focused) editing.active = editor;
      else {
        if (editing.active === editor) editing.active = null;
        void session.flush();
      }
    }}
    label="Edit this Entry"
    spellcheck={editing.spellcheck}
    slashValues={editing.slashValues}
    edgeCover={{ bottom: FEED_FADE_PX }}
    bare
  />
  <AttachmentStrip ownerKind="entry" ownerId={entry.id} hidden={removed} onremove={takeOff} class="mt-2" />
  <PendingFiles {pending} class="mt-2" />
  {#if error !== null}
    <!-- A failed save must be seen, even when the Entry runs below the composer. -->
    <div class="mt-3" {@attach (el) => el.scrollIntoView({ block: 'nearest' })}>
      <ErrorBanner
        {error}
        message="Couldn't save this entry. Your text is safe here."
        onretry={() => void session.flush()}
      />
    </div>
  {/if}
  <!-- As the text grows with the caret on its last line, the bar under it follows into view, clear of the fade. -->
  <div
    class="mt-2 flex items-center justify-between gap-2 border-t border-line pt-2"
    style:scroll-margin-bottom="{FEED_FADE_PX}px"
    {@attach (bar) => {
      if (!card) return;
      const ro = new ResizeObserver(() => {
        if (editor?.caretOnLastLine()) bar.scrollIntoView({ block: 'nearest' });
      });
      ro.observe(card);
      return () => ro.disconnect();
    }}
  >
    <div class="flex items-center gap-1">
    <Chip
      bind:ref={dateChip}
      icon={CalendarDays}
      tone={entry.page_date === nav.today ? 'plain' : 'warm'}
      hue="--hue-journal"
      aria-label="Page date: {chipLabel(entry.page_date, nav.today)}. Move to another date"
      aria-haspopup="dialog"
      aria-expanded={dateOpen}
      onclick={() => (dateOpen = !dateOpen)}
    >
      {chipLabel(entry.page_date, nav.today)}
    </Chip>
    <AttachButton {pending} size="sm" />
    </div>
    <Button
      size="sm"
      variant="primary"
      onpointerdown={(e) => e.preventDefault()}
      onclick={() => void finishAndFocus()}
    >
      Done
    </Button>
  </div>
</div>
<DatePicker
  bind:open={dateOpen}
  anchor={dateChip}
  title="Move to another date"
  today={nav.today}
  weekStart={nav.weekStart}
  value={entry.page_date}
  marked={pickerDays.marked}
  onmonthchange={(m) => (pickerMonth = m)}
  hue="--hue-journal"
  onpick={(date) => void moveEditedEntry(entry, date, () => session.flush(), nav)}
/>
