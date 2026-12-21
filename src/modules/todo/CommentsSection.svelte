<!--
  CommentsSection: a Task's Comments in the sheet, oldest first, with a composer under them.
  Comments take inline Markdown marks (bold, italic, code, links). Hover (always on a phone) shows
  edit and delete (Tab stops once per Comment, then steps through them; ↵ on the Comment edits it); Enter posts or saves and Shift+Enter adds a line break; Esc cancels an edit; clicking away or closing the Task saves it, files included, an edited comment says "edited".
  Deleting is at once with Undo. Comments belong to the current occurrence of a repeating Task.
  The list reloads from Rust after every change. `hideHeading` leaves out the "Comments N" heading (the phone
  Task sheet draws its own); `focusComposer()` puts the cursor in the composer.
-->
<script lang="ts">
  import { createQuery } from '@tanstack/svelte-query';
  import { onDestroy, tick } from 'svelte';
  import MessageSquare from '~icons/lucide/message-square';
  import Copy from '~icons/lucide/copy';
  import Pencil from '~icons/lucide/pencil';
  import Trash2 from '~icons/lucide/trash-2';
  import { takesFiles } from '../../lib/attachments/dnd';
  import { PendingFiles as PendingState } from '../../lib/attachments/pending.svelte';
  import type { Attachment, Comment } from '../../lib/ipc/bindings';
  import { rowStops } from '../../lib/row-stops';
  import AttachButton from '../../lib/ui/AttachButton.svelte';
  import AttachmentStrip from '../../lib/ui/AttachmentStrip.svelte';
  import PendingFiles from '../../lib/ui/PendingFiles.svelte';
  import IconButton from '../../lib/ui/IconButton.svelte';
  import AutoTextarea from '../../lib/ui/AutoTextarea.svelte';
  import MarkdownInline from '../../lib/ui/MarkdownInline.svelte';
  import { stampLabel } from './dates';
  import { todoClock } from './clock.svelte';
  import { todoPrefs } from './prefs.svelte';
  import { copyComment, deleteCommentWithUndo, postComment, saveCommentEdit } from './comment-actions';
  import { commentsQuery } from './queries';

  let { taskId, hideHeading = false }: { taskId: string; hideHeading?: boolean } = $props();

  const comments = createQuery(() => commentsQuery(taskId));
  const list = $derived(comments.data ?? []);

  let draft = $state('');
  let composer = $state<HTMLTextAreaElement | null>(null);

  /** Scrolls the composer into view and puts the cursor in it. */
  export function focusComposer() {
    composer?.focus({ preventScroll: true });
    composer?.scrollIntoView({ block: 'nearest' });
  }
  let editingId = $state<string | null>(null);
  let editText = $state('');
  let editField = $state<HTMLTextAreaElement | null>(null);

  /** Files waiting for the new Comment, and for the one being edited. */
  const pending = new PendingState();
  const editPending = new PendingState();
  /** Files of the Comment being edited that were taken off (nothing is removed until it is saved). */
  let removed = $state<ReadonlySet<string>>(new Set());

  async function post() {
    const body = draft.trim();
    await pending.settled();
    const files = pending.ready;
    if (!body && files.length === 0) return;
    if (await postComment(taskId, body, files)) {
      draft = '';
      pending.clear();
    }
  }

  async function startEdit(c: Comment) {
    editingId = c.id;
    editText = c.body;
    editPending.clear();
    removed = new Set();
    await tick();
    editField?.focus();
  }

  function endEdit() {
    editingId = null;
    editPending.clear();
    removed = new Set();
  }

  let saving = false;
  async function saveEdit() {
    const id = editingId;
    if (id === null || saving) return;
    saving = true;
    try {
      await save(id);
    } finally {
      saving = false;
    }
  }

  async function save(id: string) {
    // Read before any await: a save started as the Task closes runs after this component is gone,
    // and reading its derived `list` then is stale (Svelte's derived_inert warning).
    const body = editText.trim();
    const was = list.find((c) => c.id === id);
    const gone = [...removed];
    await editPending.settled();
    const add = editPending.ready;
    if (body === was?.body && add.length === 0 && gone.length === 0) {
      endEdit();
      return;
    }
    // A blank edit with no files left is not saved (Rust refuses it): the edit just ends.
    if (!body && add.length === 0 && gone.length === 0) {
      endEdit();
      return;
    }
    if (await saveCommentEdit(id, body, add, gone)) endEdit();
  }

  // Closing the Task with an edit open saves it, as clicking away does: nothing is dropped silently.
  onDestroy(() => {
    if (editingId !== null) void saveEdit();
  });

  const takeOff = (file: Attachment) => (removed = new Set([...removed, file.id]));
  const keepFocus = (e: Event) => e.preventDefault();

  /** The frame of a comment field, which grows with its text. */
  const frame =
    'rounded-sm border border-line bg-surface px-3 py-1.5 text-sm leading-normal focus:border-accent';
  const reveal =
    'opacity-0 group-hover:opacity-100 group-focus-within:opacity-100 focus-visible:opacity-100 phone:opacity-100';
</script>

<section aria-label="Comments" class="flex flex-col gap-1.5">
  {#if !hideHeading}
    <h3 class="flex items-center gap-1.5 text-[0.69rem] font-semibold tracking-[0.07em] text-faint uppercase">
      <MessageSquare class="size-3.5" />Comments{#if list.length > 0}<span class="tabular-nums">{list.length}</span>{/if}
    </h3>
  {/if}
  {#each list as c (c.id)}
    <!-- svelte-ignore a11y_no_noninteractive_element_interactions -- the row is the keyboard's stop for the Comment: ↵ edits it -->
    <div
      role="group"
      aria-label="Comment"
      class="group grid grid-cols-[1fr_auto] gap-x-2 rounded-sm bg-surface-2 px-2.5 py-1.5 text-[0.84rem] leading-normal"
      {@attach rowStops({ group: 'comment' })}
      onkeydown={(e) => {
        if (e.target === e.currentTarget && e.key === 'Enter' && !e.altKey && !e.metaKey && !e.ctrlKey && editingId === null) {
          e.preventDefault();
          void startEdit(c);
        }
      }}
    >
      {#if editingId === c.id}
        <div class="col-span-2 flex flex-col gap-1.5" use:takesFiles={() => editPending}>
          <!-- Chips and the paperclip keep the field's focus, so reaching for them does not save the edit. -->
          <div class="flex flex-col gap-1.5 empty:hidden" onmousedown={keepFocus} role="presentation">
            <AttachmentStrip ownerKind="comment" ownerId={c.id} hidden={removed} onremove={takeOff} />
            <PendingFiles pending={editPending} />
          </div>
          <div class="flex items-start gap-1">
            <AutoTextarea
              bind:ref={editField}
              bind:value={editText}
              label="Edit comment"
              maxlength={5000}
              multiline
              class="{frame} min-w-0 flex-1"
              onkeydown={(e) => {
                if (e.key === 'Enter' && !e.shiftKey && !e.isComposing) {
                  e.preventDefault();
                  void saveEdit();
                } else if (e.key === 'Escape') {
                  e.preventDefault();
                  e.stopPropagation();
                  endEdit();
                }
              }}
              onblur={() => {
                // The window losing focus (a file dialog opening) is not clicking away.
                if (document.hasFocus()) void saveEdit();
              }}
            />
            <span onmousedown={keepFocus} role="presentation"><AttachButton pending={editPending} size="sm" /></span>
          </div>
        </div>
      {:else}
        <div class="min-w-0 [overflow-wrap:anywhere] whitespace-pre-wrap empty:hidden">{#if c.body}<MarkdownInline source={c.body} />{/if}</div>
        <div class="row-span-3 col-start-2 row-start-1 flex items-start gap-0.5">
          <IconButton icon={Copy} label="Copy comment" size="xs" onclick={() => void copyComment(c)} class="{reveal} -mt-0.5" />
          <IconButton icon={Pencil} label="Edit comment" size="xs" onclick={() => void startEdit(c)} class="{reveal} -mt-0.5" />
          <IconButton icon={Trash2} label="Delete comment" size="xs" onclick={() => void deleteCommentWithUndo(c)} class="{reveal} -mt-0.5" />
        </div>
        <AttachmentStrip ownerKind="comment" ownerId={c.id} class="mt-1.5" />
        <small class="text-[0.72rem] text-faint">
          {stampLabel(c.created_at, todoClock.today, todoPrefs.timeFormat)}{c.edited ? ' · edited' : ''}
        </small>
      {/if}
    </div>
  {/each}
  <div use:takesFiles={() => pending} class="flex flex-col gap-1.5 rounded-sm data-dropping:outline-2 data-dropping:outline-accent">
    <PendingFiles {pending} />
    <div class="flex items-start gap-1">
      <AutoTextarea
        bind:ref={composer}
        bind:value={draft}
        label="Add a comment"
        placeholder="Add a comment…  (↵ to post, ⇧↵ for a new line)"
        maxlength={5000}
        multiline
        class="{frame} min-w-0 flex-1"
        onkeydown={(e) => {
          if (e.key === 'Enter' && !e.shiftKey && !e.isComposing) {
            e.preventDefault();
            void post();
          }
        }}
      />
      <AttachButton {pending} size="sm" />
    </div>
  </div>
</section>
