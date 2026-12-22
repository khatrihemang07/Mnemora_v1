<!--
  CommentsSheet: a Task's Comments on a phone, a bottom sheet over the Task sheet (it opens from the
  pinned "Add a comment" pill with the cursor in the composer, and from "Show all" or the newest
  comment's card without). Heading "Comments", the Task's title in one muted line with › (a tap closes
  back to the Task sheet), then each Comment as a card: its time, ⋯ (Edit, Delete with Undo) and the
  text in the content font. The composer is the sheet's footer, above the keyboard: a one-line
  "Add a comment" pill while empty and unfocused, a tall rounded box with a teal send circle (dimmed
  until there is text) once focused or typed in. Enter adds a new line; Send posts, clears, keeps the
  cursor and scrolls the new Comment into view. Edit puts the text in the composer ("Editing comment",
  ✕ to cancel) and Send saves it. Opens at most 80% of the screen.
-->
<script lang="ts">
  import { createQuery } from '@tanstack/svelte-query';
  import { tick, untrack } from 'svelte';
  import ChevronRight from '~icons/lucide/chevron-right';
  import Ellipsis from '~icons/lucide/ellipsis';
  import Copy from '~icons/lucide/copy';
  import Pencil from '~icons/lucide/pencil';
  import SendHorizontal from '~icons/lucide/send-horizontal';
  import Trash2 from '~icons/lucide/trash-2';
  import X from '~icons/lucide/x';
  import { takesFiles } from '../../lib/attachments/dnd';
  import { PendingFiles as PendingState } from '../../lib/attachments/pending.svelte';
  import type { Attachment, Comment } from '../../lib/ipc/bindings';
  import AttachButton from '../../lib/ui/AttachButton.svelte';
  import AttachmentStrip from '../../lib/ui/AttachmentStrip.svelte';
  import PendingFiles from '../../lib/ui/PendingFiles.svelte';
  import AutoTextarea from '../../lib/ui/AutoTextarea.svelte';
  import IconButton from '../../lib/ui/IconButton.svelte';
  import MarkdownInline from '../../lib/ui/MarkdownInline.svelte';
  import { prefersReducedMotion } from '../../lib/ui/reduced-motion';
  import Sheet from '../../lib/ui/Sheet.svelte';
  import SheetHeading from '../../lib/ui/SheetHeading.svelte';
  import { todoClock } from './clock.svelte';
  import { copyComment, deleteCommentWithUndo, postComment, saveCommentEdit } from './comment-actions';
  import { commentSave } from './comment-composer';
  import { followField } from './task-edit-view';
  import { commentStamp } from './dates';
  import { todoPrefs } from './prefs.svelte';
  import { commentsQuery } from './queries';

  interface Props {
    open: boolean;
    taskId: string;
    /** The Task's title as plain text, for the line under the heading. */
    taskTitle: string;
    /** Put the cursor in the composer once the sheet is up. */
    focus: boolean;
    onclose: () => void;
  }
  let { open, taskId, taskTitle, focus, onclose }: Props = $props();

  /** The sheet is this far up (ms) before the keyboard is asked for, so the two do not fight. */
  const FOCUS_DELAY_MS = 350;
  const MAX_COMPOSER_PX = 150;

  const comments = createQuery(() => ({ ...commentsQuery(taskId), enabled: open }));
  const list = $derived(comments.data ?? []);

  let draft = $state('');
  let composer = $state<HTMLTextAreaElement | null>(null);
  let focused = $state(false);
  let editingId = $state<string | null>(null);
  /** The text the edit opened on (an untouched draft moves along with the stored one). */
  let editBase = '';
  let menuFor = $state<Comment | null>(null);
  let listEl = $state<HTMLElement | null>(null);
  let scrollToNew = false;

  const pending = new PendingState();
  /** Files of the Comment being edited that the person has taken off (nothing is removed until Send). */
  let removed = $state<ReadonlySet<string>>(new Set());

  const tall = $derived(focused || draft !== '' || pending.items.length > 0 || editingId !== null);
  // A Comment is text or files; the edit's last say is Rust's, which refuses an empty one.
  const canSend = $derived(draft.trim() !== '' || pending.hasFiles || editingId !== null);

  $effect(() => {
    if (!open) return;
    draft = '';
    editingId = null;
    menuFor = null;
    pending.clear();
    removed = new Set();
    if (!focus) return;
    const t = setTimeout(() => composer?.focus({ preventScroll: true }), FOCUS_DELAY_MS);
    return () => clearTimeout(t);
  });

  // A change that lands while an edit is open (Sync, the AI) shows if the text is untouched.
  $effect(() => {
    const stored = list.find((c) => c.id === editingId)?.body;
    if (stored === undefined) return;
    untrack(() => {
      const next = followField(draft, editBase, stored);
      draft = next.draft;
      editBase = next.base;
    });
  });

  // A Comment just posted: once the list has it, bring it into view above the composer.
  $effect(() => {
    void list.length;
    if (!scrollToNew) return;
    scrollToNew = false;
    void tick().then(() => {
      const cards = listEl?.querySelectorAll('[data-comment]');
      cards?.[cards.length - 1]?.scrollIntoView({
        block: 'end',
        behavior: prefersReducedMotion() ? 'auto' : 'smooth',
      });
    });
  });

  function reset() {
    draft = '';
    pending.clear();
    removed = new Set();
  }

  async function send() {
    const body = draft.trim();
    await pending.settled();
    const add = pending.ready;
    if (!body && add.length === 0 && editingId === null) return;
    const id = editingId;
    if (id !== null) {
      // The edit ends only once it is saved: a failure keeps the text, the files and the edit.
      const stored = list.find((c) => c.id === id)?.body ?? editBase;
      const text = commentSave(draft, editBase, stored, add.length > 0 || removed.size > 0);
      if (text === null || (await saveCommentEdit(id, text, add, [...removed]))) {
        editingId = null;
        reset();
      }
    } else {
      scrollToNew = true;
      if (await postComment(taskId, body, add)) reset();
      else scrollToNew = false;
    }
    composer?.focus({ preventScroll: true });
  }

  function startEdit(c: Comment) {
    menuFor = null;
    editingId = c.id;
    draft = editBase = c.body;
    pending.clear();
    removed = new Set();
    setTimeout(() => composer?.focus({ preventScroll: true }), FOCUS_DELAY_MS / 2);
  }

  function cancelEdit() {
    editingId = null;
    reset();
  }

  const takeOff = (file: Attachment) => (removed = new Set([...removed, file.id]));

  /** Closing with an edit open saves it (the edit is not dropped silently); a failed save keeps the sheet. */
  async function close() {
    if (editingId !== null) {
      await send();
      if (editingId !== null) return;
    }
    onclose();
  }

  const keepFocus = (e: Event) => e.preventDefault();
  const menuRow =
    'flex min-h-14 w-full cursor-pointer items-center gap-4 px-5 text-left text-md text-ink active:bg-active';
</script>

{#snippet footer()}
  <div class="bg-pop px-3 pt-1.5 pb-2.5">
    {#if editingId !== null}
      <div class="flex items-center justify-between px-1 pb-1.5 text-sm text-muted">
        <span>Editing comment</span>
        <IconButton icon={X} label="Cancel edit" size="sm" onmousedown={keepFocus} onclick={cancelEdit} />
      </div>
    {/if}
    <div
      use:takesFiles={() => pending}
      class="flex flex-col rounded-[26px] bg-active focus-within:shadow-[0_0_0_2px_var(--ring)] data-dropping:shadow-[0_0_0_2px_var(--ring)] {tall ? 'min-h-28' : ''}"
    >
      {#if editingId !== null}
        <AttachmentStrip ownerKind="comment" ownerId={editingId} hidden={removed} onremove={takeOff} class="px-4 pt-3" />
      {/if}
      <PendingFiles {pending} class="px-4 pt-3" />
      <div class="flex {tall ? 'flex-col' : 'items-center'}">
        <AutoTextarea
          bind:ref={composer}
          bind:value={draft}
          label="Add a comment"
          placeholder="Add a comment"
          maxlength={5000}
          multiline
          enterBreaks
          data-bare
          maxHeight={MAX_COMPOSER_PX}
          onfocus={() => (focused = true)}
          onblur={() => (focused = false)}
          class="min-w-0 flex-1 px-5 font-content text-md leading-[1.4] {tall ? 'pt-4' : 'py-3.5'}"
        />
        {#if !tall}<AttachButton {pending} class="mr-2 size-9" />{/if}
      </div>
      {#if tall}
        <div class="flex items-center justify-between px-2.5 pt-1 pb-2.5">
          <AttachButton {pending} class="size-11" />
          <button
            type="button"
            aria-label="Send comment"
            disabled={!canSend}
            onpointerdown={keepFocus}
            onclick={() => void send()}
            class="grid size-11 cursor-pointer place-items-center rounded-full bg-hue-todo text-on-accent transition-opacity duration-(--dur) ease-out disabled:cursor-default disabled:opacity-35"
          >
            <SendHorizontal class="size-5" />
          </button>
        </div>
      {/if}
    </div>
  </div>
{/snippet}

<Sheet {open} title="Comments" bare openHeight={0.8} {footer} onclose={() => void close()}>
  <div class="pt-5">
    <div class="sticky z-[3] bg-pop px-4 pb-2" style="top: env(safe-area-inset-top)">
      <SheetHeading class="px-0 pt-1.5">Comments</SheetHeading>
      <button
        type="button"
        onclick={() => void close()}
        aria-label="Back to the Task: {taskTitle}"
        class="flex min-h-9 w-full cursor-pointer items-center justify-between gap-2 text-sm text-muted"
      >
        <span class="truncate font-content">{taskTitle}</span>
        <ChevronRight class="size-4 shrink-0" />
      </button>
    </div>
    <div bind:this={listEl} class="px-2 pt-2 pb-3">
      {#each list as c (c.id)}
        <div data-comment class="mb-1 scroll-mb-24 rounded-md border border-line bg-surface-2 py-1 pr-1.5 pl-4 shadow-card">
          <div class="flex items-center justify-between text-sm text-muted">
            <span class="tabular-nums">{commentStamp(c.created_at, todoClock.today, todoPrefs.timeFormat)}{c.edited ? ' · edited' : ''}</span>
            <IconButton icon={Ellipsis} label="Comment actions" class="size-11" onclick={() => (menuFor = c)} />
          </div>
          <div class="pr-2.5 pb-3 font-content text-base [overflow-wrap:anywhere] whitespace-pre-wrap empty:hidden">
            {#if c.body}<MarkdownInline source={c.body} />{/if}
          </div>
          <AttachmentStrip ownerKind="comment" ownerId={c.id} class="pr-2.5 pb-3" />
        </div>
      {:else}
        {#if !comments.isPending}<p class="py-6 text-center text-muted">No comments yet.</p>{/if}
      {/each}
    </div>
  </div>
</Sheet>

<Sheet open={menuFor !== null} title="Comment" bare onclose={() => (menuFor = null)}>
  <div class="pt-5 pb-3">
    <button type="button" onclick={() => menuFor && startEdit(menuFor)} class={menuRow}>
      <Pencil class="size-6 text-muted" /><span>Edit</span>
    </button>
    <button
      type="button"
      onclick={() => {
        const c = menuFor;
        menuFor = null;
        if (c) void copyComment(c);
      }}
      class={menuRow}
    >
      <Copy class="size-6 text-muted" /><span>Copy</span>
    </button>
    <button
      type="button"
      onclick={() => {
        const c = menuFor;
        menuFor = null;
        if (c) void deleteCommentWithUndo(c);
      }}
      class={menuRow.replace('text-ink', 'text-danger')}
    >
      <Trash2 class="size-6" /><span>Delete</span>
    </button>
  </div>
</Sheet>
