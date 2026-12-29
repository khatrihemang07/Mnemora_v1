<!--
  EntryComposer: the writing box, with no idea where it sits (the Journal's dock, the New entry sheet).
  The first visible character creates the Entry; later typing autosaves after a pause. Finishing
  (Enter, ⌘/Ctrl+Enter or the check; Shift+Enter is a new line, and on a phone Return is too) clears
  the box and calls `onfinished(id, date)`: the Entry's id (null when a cleared Entry was discarded
  with an Undo) and the Page it went to. Clearing the text and finishing (any way, including
  clicking away or leaving) discards the Entry; while the box keeps focus, empty text just waits.
  A failed save keeps the text and shows a banner; the next edit retries. The date chip puts the
  Entry on any other Page, past or future (`date`, null is Today; reset to Today on finish).
  A paperclip (a menu of Photos, Camera and File on a phone), a paste or a drop attaches files: they sit as
  chips above the row and go with the Entry when it is finished (text is optional then).
  Esc finishes and blurs unless the host gives `onescape`. Hiding the window only saves; closing it
  is a finish. Hosts read `text`, `error`, `focused` and `dateOpen` through bindings, and call
  `focus()`, `blur()`, `finish()`, `hasContent()` through `bind:this`. Leaving (unmount) finishes what
  was written, then calls `onleave`.
  `commenting` (the Journal's dock and New entry sheet, while Todo is on) adds the comment mode: a task
  button picks the Task the box writes on, and the "/" menu offers "Comment on a task" for the same
  list; then Enter or the tick posts the text as a comment, and nothing else posts (Esc, blur, Back,
  hiding and closing the window keep the text as its draft). `oncommented(task)` follows a post.
  `sendComment`, `discardComment`, `openPicker` are exported for the hosts' leave question and menu,
  and `parkComment` for the host that has to take the comment out of the box (its files wait with it).
-->
<script lang="ts">
  import { onDestroy, onMount, untrack } from 'svelte';
  import CalendarDays from '~icons/lucide/calendar-days';
  import Check from '~icons/lucide/check';
  import SquareCheckBig from '~icons/lucide/square-check-big';
  import X from '~icons/lucide/x';
  import { takesFiles } from '../../lib/attachments/dnd';
  import { PendingFiles as PendingState } from '../../lib/attachments/pending.svelte';
  import { shareInbox } from '../../lib/attachments/share.svelte';
  import { setTimer } from '../../lib/timing';
  import AttachButton from '../../lib/ui/AttachButton.svelte';
  import PendingFiles from '../../lib/ui/PendingFiles.svelte';
  import { notifyUndo } from '../../lib/ui/toast';
  import Chip from '../../lib/ui/Chip.svelte';
  import DatePicker from '../../lib/ui/DatePicker.svelte';
  import ErrorBanner from '../../lib/ui/ErrorBanner.svelte';
  import IconButton from '../../lib/ui/IconButton.svelte';
  import MarkdownEditor from '../../lib/ui/MarkdownEditor.svelte';
  import type { WeekStart } from '../../lib/ui/calendar';
  import { viewport } from '../../lib/viewport.svelte';
  import { dayHue } from '../../lib/time/day-heading';
  import type { SlashAction, SlashValues } from '../../lib/ui/markdown/slash';
  import { Composer } from './composer';
  import {
    type CommentTarget,
    blurFinishes,
    clearBoxFiles,
    exitFinishes,
    parkBox,
  } from './comment-mode';
  import type { CommentMode } from './comment-mode.svelte';
  import { chipLabel, localDateString } from './dates';
  import { entryRemoval } from './entry-removal';
  import { useMarkedDays } from './marked-days.svelte';
  import TaskPicker from './TaskPicker.svelte';
  import {
    createEntry,
    createEntryWithFiles,
    deleteEntry,
    deviceWrittenWhere,
    invalidateJournal,
    moveEntry,
    restoreEntry,
    updateEntry,
    updateEntryWithFiles,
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
    commenting = null,
    oncommented,
    attached = $bindable(false),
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
    /** The task-comment mode, while Todo is on (the Journal's dock and the New entry sheet). */
    commenting?: CommentMode<PendingState> | null;
    /** A comment was posted from the box: the Task it went to. */
    oncommented?: (task: CommentTarget) => void;
    /** Whether files are waiting in the box (a comment with files is written, even with no text). */
    attached?: boolean;
  } = $props();

  let editor = $state<Editor | null>(null);
  let dateChip = $state<HTMLButtonElement | null>(null);
  let boxEl = $state<HTMLDivElement | null>(null);
  let pickerOpen = $state(false);
  const pageDate = $derived(date ?? today);
  /** The box is writing a task comment: Enter posts it, and nothing saves it as a Journal line. */
  const inComment = $derived(commenting?.commenting ?? false);
  /** A comment is being posted: the box takes no typing and no change of aim until it ends. */
  const posting = $derived(commenting?.sending ?? false);
  /** The "/" menu's "Comment on a task", offered only while Todo is on (the host gives `commenting`). */
  const commentSlash = $derived<SlashAction[]>(
    commenting
      ? [
          {
            id: 'comment-task',
            label: 'Comment on a task',
            keywords: 'comment remark task-comment',
            kind: 'action',
            run: () => openPicker(),
          },
        ]
      : [],
  );

  const removal = entryRemoval({
    deleteEntry,
    restoreEntry,
    invalidate: invalidateJournal,
    notifyUndo,
  });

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
    attach: async (id, body, sessionId, chosen, files) => {
      let entry: { id: string };
      if (id === null) {
        const now = new Date();
        entry = await createEntryWithFiles(
          chosen ?? localDateString(now),
          body,
          deviceWrittenWhere(now),
          sessionId,
          files,
        );
        oncreate?.(entry.id);
      } else {
        entry = await updateEntryWithFiles(id, body, sessionId, files, []);
      }
      error = null;
      return entry;
    },
    discard: removal.discard,
    drop: removal.drop,
    setTimer,
    newSessionId: () => crypto.randomUUID(),
    onError: (e) => {
      error = e;
    },
  });

  /** Files waiting to go with the Entry: they attach when the box is finished. */
  let pending = $state.raw(new PendingState());
  $effect(() => {
    composer.files = pending.ready;
  });
  $effect(() => {
    attached = pending.hasFiles;
  });

  // Share → Mnemora (Android): a share waiting in the inbox lands here, unsaved: its files become
  // chips and its text (a link, a note) joins the box.
  $effect(() => {
    if (shareInbox.item === null) return;
    const shared = shareInbox.take();
    if (!shared) return;
    pending.add(shared.files);
    if (shared.text) {
      text = text.trim() ? `${text}\n${shared.text}` : shared.text;
      // A comment being written keeps the share as its draft; only a Journal line goes to the Composer.
      if (commenting?.commenting) commenting.input(text);
      else composer.input(text);
    }
    editor?.focus();
  });

  // The chip is the one source of the date; the composer follows it (and moves an Entry already made).
  $effect(() => composer.setPageDate(date));

  export const focus = () => editor?.focus();
  export const blur = () => editor?.blur();
  /** Whether the caret is on the box's first line, where ↑ leaves for the feed. */
  export const caretOnFirstLine = () => editor?.caretOnFirstLine() ?? false;
  /** Whether anything but blanks is written, or a file is waiting. */
  export const hasContent = () => text.trim() !== '' || pending.hasFiles;

  /** Finishes, or discards a cleared Entry. `refocus` is off when focus is leaving on purpose. */
  export async function finish(returnFocus = true) {
    // Files still being read join the Entry: wait for them, then hand over what is ready.
    const finishedOn = pageDate; // before any await: the box may be gone by then
    await pending.settled();
    composer.files = pending.ready;
    if (!(await composer.finish())) return;
    pending.clear();
    const id = composer.lastFinishedId;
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

  /** Posts the text and files as a comment on the picked Task (the only thing that posts one). */
  export async function sendComment(): Promise<boolean> {
    const c = commenting;
    if (!c?.commenting) return false;
    if (!c.target) {
      // After a tick: "Post" in the leave question gets here, and its dialog hands focus back first.
      setTimeout(openPicker);
      return false;
    }
    const task = c.target;
    const files = pending; // the comment's own, even if the box lets it go while sending
    const ok = await c.send(text, async () => {
      // Files still importing join the comment.
      await files.settled();
      return files.ready;
    });
    if (ok) {
      text = '';
      clearBoxFiles(pending, composer);
      if (refocus && !viewport.isPhone) editor?.focus();
      oncommented?.(task);
    }
    return ok;
  }

  /** Opens the "Comment on a task" list (the "/" menu's item, and the task button's). */
  export function openPicker(): void {
    if (commenting) pickerOpen = true;
  }

  /**
   * Brings a kept comment back into the box, only while it is still empty. An Entry the composer
   * still holds with its text erased goes first, so the next line is a new one.
   */
  export async function restoreComment() {
    const kept = await commenting?.restore(() => !text.trim() && !pending.hasFiles);
    // Let go again while the Task was being read (the sheet opened): it stays kept, not shown.
    if (kept === null || kept === undefined || !commenting?.commenting) return;
    text = kept;
    pending = commenting.takeFiles() ?? pending;
    await composer.release();
    composer.files = pending.ready;
  }

  /**
   * Lets the comment go without posting it: the box writes Journal lines again, empty. The host
   * passes the mode, as `commenting` is already null once Todo is off.
   */
  export function parkComment(mode: CommentMode<PendingState>): void {
    if (!mode.commenting) return;
    pending = parkBox(mode, pending, composer, text, () => new PendingState());
    text = '';
  }

  /** Drops what the comment held (the question's Discard): nothing is posted or kept. */
  export function discardComment(): void {
    commenting?.cancel();
    text = '';
    clearBoxFiles(pending, composer);
  }

  /**
   * A Task was picked. Writing a comment keeps the text as its draft first, then the Entry the text
   * made (if any) is removed quietly: the text is only a comment from now on.
   */
  async function pickTask(task: CommentTarget) {
    const c = commenting;
    if (!c) return;
    if (c.commenting) {
      // Another Task: the box already holds the comment, so only the aim changes.
      c.pick(task, text);
      return;
    }
    c.pick(task, text);
    // A failed removal keeps the Entry and its text in the box as a Journal line.
    if ((await composer.release()) === null) c.cancel();
    composer.files = pending.ready;
    editor?.focus();
  }

  /** The × on the task chip: back to Journal lines, with the text kept as an Entry. */
  function cancelComment() {
    const kept = text;
    commenting?.cancel();
    composer.files = pending.ready;
    if (kept.trim()) composer.input(kept);
    editor?.focus();
  }

  /** A key or click that would leave the box: in comment mode it posts nothing. */
  function escapeKey() {
    if (onescape) onescape();
    else if (exitFinishes('escape', inComment)) void escape();
  }

  onMount(() => {
    if (autofocus) editor?.focus();
    // Hiding (switching apps) only saves: the box may still have focus, so a blank one waits.
    // Closing is a finish, best effort: a blank box discards, anything else saves. A comment is
    // already kept as it is written, so hiding or closing posts and saves nothing.
    const hidden = () => {
      if (document.visibilityState === 'hidden' && exitFinishes('hidden', inComment)) {
        void composer.saveNow();
      }
    };
    const leaving = () => {
      if (exitFinishes('closing', inComment)) void settle();
    };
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
    if (!exitFinishes('leave', inComment)) return;
    if (composer.text.trim() || composer.cleared || composer.files.length > 0) {
      void composer.finish().then(() => onleave?.());
    }
  });

  // The picker's coral dots: days that already have Entries.
  let pickerMonth = $state(untrack(() => today).slice(0, 7));
  const pickerDays = useMarkedDays(() => ({ month: pickerMonth, open: dateOpen }));
</script>

{#if commenting?.error}
  <div class="mb-2">
    <ErrorBanner
      error={commenting.error}
      message={commenting.error}
      onretry={() => void sendComment()}
    />
  </div>
{/if}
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
  bind:this={boxEl}
  use:takesFiles={() => pending}
  data-commenting={inComment ? '' : undefined}
  class="flex flex-col gap-2 rounded-md border border-line bg-surface p-2 shadow-card
    transition-colors duration-(--dur) ease-out focus-within:border-accent data-dropping:border-accent
    data-[commenting]:border-accent data-[commenting]:bg-accent-soft"
  {onkeydowncapture}
>
  <PendingFiles {pending} />
  {#if commenting && inComment}
    <div class="flex min-w-0 max-w-full items-center gap-1 self-start rounded-md border border-accent bg-surface py-1 pr-1 pl-2 text-sm">
      <button
        type="button"
        class="flex min-w-0 items-start gap-1.5 text-left"
        disabled={posting}
        aria-label={commenting.target
          ? `Commenting on ${commenting.target.title}. Choose another task`
          : 'Pick a task for this comment'}
        aria-expanded={pickerOpen}
        onclick={() => (pickerOpen = true)}
      >
        <SquareCheckBig class="mt-0.5 size-3.5 shrink-0" aria-hidden="true" />
        <span class="line-clamp-2 min-w-0 [overflow-wrap:anywhere]">
          {commenting.target ? commenting.target.title : 'Pick a task for this comment'}
        </span>
      </button>
      <IconButton
        icon={X}
        label="Stop commenting"
        size="xs"
        variant="quiet"
        tooltipSide="top"
        disabled={posting}
        onpointerdown={(e) => e.preventDefault()}
        onclick={cancelComment}
      />
    </div>
  {/if}
  <div class="flex items-end gap-2">
  {#if !inComment}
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
  {/if}
  <MarkdownEditor
    bind:this={editor}
    value={text}
    onchange={(t) => {
      text = t;
      if (commenting?.commenting) {
        commenting.input(t);
        return;
      }
      oninput?.(t);
      composer.input(t);
    }}
    onfinish={() => void (inComment ? sendComment() : finish())}
    onescape={escapeKey}
    onfocuschange={(f) => {
      focused = f;
      onfocuschange?.(f, editor);
      if (!f && blurFinishes(inComment, pickerOpen)) void settle();
    }}
    label={inComment ? 'Write a comment' : 'Write a Journal Entry'}
    placeholder={inComment ? 'Write a comment…' : 'Write…'}
    readonly={posting}
    {spellcheck}
    {slashValues}
    slashActions={commentSlash}
    maxHeight="12rem"
    edgeCover={{}}
    bare
    class="min-h-8 flex-1 px-1 py-1"
  />
  {#if commenting && !inComment}
    <IconButton
      icon={SquareCheckBig}
      label="Comment on a task"
      tooltipSide="top"
      onpointerdown={(e) => e.preventDefault()}
      onclick={() => (pickerOpen = true)}
    />
  {/if}
  <AttachButton {pending} class="self-start" />
  <IconButton
    icon={Check}
    label={inComment ? 'Post comment' : 'Finish Entry'}
    disabled={posting}
    shortcut="↵"
    tooltipSide="top"
    onpointerdown={(e) => e.preventDefault()}
    onclick={() => void (inComment ? sendComment() : finish())}
  />
</div>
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
{#if commenting}
  <TaskPicker
    bind:open={pickerOpen}
    anchor={boxEl}
    mode={commenting}
    {today}
    onpick={(task) => void pickTask(task)}
    onclosed={() => editor?.focus()}
  />
{/if}
