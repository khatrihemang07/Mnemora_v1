<!--
  CommentsSection: a Task's Comments in the desktop Task modal (the phone has CommentsSheet), oldest
  first. With Comments, a hairlined fold header "⌄ Comments n" (like Sub-tasks'); each Comment is an
  11px muted time ("Today 8:11 AM" or "Today 08:11" by the time Setting, then "· edited"), its text
  (inline Markdown), image Attachments at their own shape (at most 290px tall) and other files as chips.
  No avatar, no name. Hover (or focus) shows a ⋯ on the time line: Edit, Copy, Delete (at once, with Undo). Tab stops once per Comment,
  then steps through its buttons; ↵ on the Comment edits it. Editing is in place: ↵ saves, ⇧↵ adds a line,
  Esc cancels, clicking away or closing the Task saves it, files included; an edited Comment says "edited".
  Comments belong to the current occurrence of a repeating Task. The list reloads from Rust after every change.

  The composer is one line, a filled 430px pill "Comment" with 📎 at its right, until it is clicked or C is
  pressed (`focusComposer()`); then it is a grey-bordered box: a multi-line "Comment" field and, under it, 📎 at
  the left, × (cancel, on a grey square) and a square accent ↑ (send, dimmed while empty) at the right. ↵ posts and keeps the box
  open with the cursor in it, ⇧↵ adds a line, Esc or × collapses it, asking Post / Discard / Keep editing
  first when something is typed or attached. Files pasted, dropped or picked join the new Comment.
  The composer is always pinned to the bottom of the main column, in a strip under it (`dock`, outside
  the scroller, which cuts the Comments off cleanly), and grows upward; a posted Comment scrolls to just
  above it.
-->
<script lang="ts">
  import { createQuery } from '@tanstack/svelte-query';
  import { onDestroy, tick, untrack } from 'svelte';
  import ArrowUp from '~icons/lucide/arrow-up';
  import ChevronDown from '~icons/lucide/chevron-down';
  import ChevronRight from '~icons/lucide/chevron-right';
  import Copy from '~icons/lucide/copy';
  import Ellipsis from '~icons/lucide/ellipsis';
  import Pencil from '~icons/lucide/pencil';
  import Trash2 from '~icons/lucide/trash-2';
  import X from '~icons/lucide/x';
  import { takesFiles } from '../../lib/attachments/dnd';
  import { PendingFiles as PendingState } from '../../lib/attachments/pending.svelte';
  import type { Attachment, Comment } from '../../lib/ipc/bindings';
  import { rowStops } from '../../lib/row-stops';
  import AttachButton from '../../lib/ui/AttachButton.svelte';
  import AttachmentStrip from '../../lib/ui/AttachmentStrip.svelte';
  import AutoTextarea from '../../lib/ui/AutoTextarea.svelte';
  import IconButton from '../../lib/ui/IconButton.svelte';
  import MarkdownInline from '../../lib/ui/MarkdownInline.svelte';
  import Menu, { type MenuAnchor, type MenuItem } from '../../lib/ui/Menu.svelte';
  import PendingFiles from '../../lib/ui/PendingFiles.svelte';
  import { prefersReducedMotion } from '../../lib/ui/reduced-motion';
  import UnsavedDialog from '../../lib/ui/UnsavedDialog.svelte';
  import { todoClock } from './clock.svelte';
  import { canSendComment, composerKey, leaveDecision, commentSave } from './comment-composer';
  import { copyComment, deleteCommentWithUndo, postComment, saveCommentEdit } from './comment-actions';
  import { followField } from './task-edit-view';
  import { stampLabel } from './dates';
  import { followEnd } from './follow-end';
  import { todoPrefs } from './prefs.svelte';
  import { commentsQuery } from './queries';

  /** `dock` is the strip under the modal's scroller: the composer moves into it. */
  let { taskId, dock = null }: { taskId: string; dock?: HTMLElement | null } = $props();

  const comments = createQuery(() => commentsQuery(taskId));
  const list = $derived(comments.data ?? []);

  let folded = $state(false);
  let draft = $state('');
  let composer = $state<HTMLTextAreaElement | null>(null);
  let pill = $state<HTMLButtonElement | null>(null);
  let root = $state<HTMLElement | null>(null);
  let open = $state(false);
  let asking = $state(false);
  let scrollToNew = false;

  let editingId = $state<string | null>(null);
  /** The text the edit opened on (an untouched field moves along with the stored one). */
  let editBase = '';
  let editText = $state('');
  let editField = $state<HTMLTextAreaElement | null>(null);

  /** Files waiting for the new Comment, and for the one being edited. */
  const pending = new PendingState();
  const editPending = new PendingState();
  /** Files of the Comment being edited that were taken off (nothing is removed until it is saved). */
  let removed = $state<ReadonlySet<string>>(new Set());

  /** Picking a file from the pill's 📎 opens the box too: the files are shown there. */
  const expanded = $derived(open || pending.items.length > 0);
  const canSend = $derived(canSendComment(draft, pending.hasFiles));

  /** Opens the box and puts the cursor in it (C, and a click on the pill). */
  export async function focusComposer() {
    open = true;
    await tick();
    composer?.focus({ preventScroll: true });
  }

  function collapse(returnFocus: boolean) {
    open = false;
    draft = '';
    pending.clear();
    if (returnFocus) void tick().then(() => pill?.focus({ preventScroll: true }));
  }

  /** × and Esc: collapse at once, or ask first about what was typed. */
  function leave() {
    if (leaveDecision(draft, pending.hasFiles) === 'ask') asking = true;
    else collapse(true);
  }

  async function post(): Promise<boolean> {
    const body = draft.trim();
    await pending.settled();
    const files = pending.ready;
    if (!body && files.length === 0) return false;
    scrollToNew = true;
    folded = false;
    if (await postComment(taskId, body, files)) {
      draft = '';
      pending.clear();
      return true;
    }
    scrollToNew = false;
    return false;
  }

  async function send() {
    await post();
    composer?.focus({ preventScroll: true });
  }

  async function answerPost() {
    asking = false;
    if (await post()) collapse(true);
  }

  // A Comment just posted: once the list has it, scroll so it sits just above the pinned composer. The
  // Comments end the column, so that is the column's end.
  $effect(() => {
    void list.length;
    if (!scrollToNew) return;
    scrollToNew = false;
    void tick().then(() => {
      const scroller = root?.closest<HTMLElement>('[data-sheet-scroll]');
      const rows = root?.querySelectorAll('[data-comment]');
      const row = rows?.[rows.length - 1];
      if (!scroller || !row || gone) return;
      // Its files arrive a moment after it does: stay at the end while it grows.
      stopFollowing();
      stopFollowing = followEnd(scroller, row, prefersReducedMotion() ? 'auto' : 'smooth');
    });
  });
  let stopFollowing = () => {};
  let gone = false;
  onDestroy(() => {
    gone = true;
    stopFollowing();
  });

  // A change that lands while an edit is open (Sync, the AI) shows if the text is untouched.
  $effect(() => {
    const stored = list.find((c) => c.id === editingId)?.body;
    if (stored === undefined) return;
    untrack(() => {
      const next = followField(editText, editBase, stored);
      editText = next.draft;
      editBase = next.base;
    });
  });

  async function startEdit(c: Comment) {
    editingId = c.id;
    editText = editBase = c.body;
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
    const typed = editText;
    const stored = list.find((c) => c.id === id)?.body ?? editBase;
    const base = editBase;
    const gone = [...removed];
    await editPending.settled();
    const add = editPending.ready;
    const body = commentSave(typed, base, stored, add.length > 0 || gone.length > 0);
    if (body === null) {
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

  // The ⋯ menu of one Comment.
  let menuFor = $state.raw<Comment | null>(null);
  let menuAnchor = $state.raw<MenuAnchor | null>(null);
  let menuOpen = $state(false);
  function openMenu(c: Comment, anchor: MenuAnchor) {
    menuFor = c;
    menuAnchor = anchor;
    menuOpen = true;
  }
  const actions: MenuItem[] = $derived.by(() => {
    const c = menuFor;
    if (!c) return [];
    return [
      { label: 'Edit', icon: Pencil, onselect: () => void startEdit(c) },
      { label: 'Copy', icon: Copy, onselect: () => void copyComment(c) },
      {
        label: 'Delete',
        icon: Trash2,
        danger: true,
        separatorBefore: true,
        onselect: () => void deleteCommentWithUndo(c),
      },
    ];
  });

  /** The frame of the edit field, which grows with its text. */
  const frame =
    'rounded-sm border border-line bg-surface px-3 py-1.5 text-sm leading-normal focus:border-accent';
  /** Moves the composer into `target` (the strip under the scroller) and back when it lets go. */
  const dockWhen = (target: HTMLElement | null) => (node: HTMLElement) => {
    if (!target) return;
    const home = document.createComment('');
    node.before(home);
    target.append(node);
    return () => home.replaceWith(node);
  };
  const reveal = 'opacity-0 group-hover:opacity-100 group-focus-within:opacity-100 focus-visible:opacity-100';
</script>

<section bind:this={root} aria-label="Comments" class="flex flex-col">
  {#if list.length > 0}
    <div class="flex min-h-8 items-center border-b border-hairline">
      <button
        type="button"
        aria-expanded={!folded}
        onclick={() => (folded = !folded)}
        class="-ml-5.5 flex min-h-8 cursor-pointer items-center gap-1 rounded-sm pr-1 pl-0.5 text-[0.8125rem] font-bold text-ink"
      >
        {#if folded}<ChevronRight class="size-4 text-muted" />{:else}<ChevronDown class="size-4 text-muted" />{/if}
        <span class="font-content">Comments</span>
        <span class="font-normal text-muted tabular-nums">{list.length}</span>
      </button>
    </div>
  {/if}
  {#if !folded}
    {#each list as c (c.id)}
      <!-- svelte-ignore a11y_no_noninteractive_element_interactions -- the row is the keyboard's stop for the Comment: ↵ edits it -->
      <div
        data-comment
        role="group"
        aria-label="Comment"
        class="group rounded-sm py-4 text-[0.8125rem] leading-normal"
        {@attach rowStops({ group: 'comment', onmenu: () => root && openMenu(c, (document.activeElement as HTMLElement | null) ?? root) })}
        onkeydown={(e) => {
          if (e.target === e.currentTarget && e.key === 'Enter' && !e.altKey && !e.metaKey && !e.ctrlKey && editingId === null) {
            e.preventDefault();
            void startEdit(c);
          }
        }}
      >
        {#if editingId === c.id}
          <div class="flex flex-col gap-1.5 pr-0" use:takesFiles={() => editPending}>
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
          <div class="flex h-4 items-center justify-between gap-2">
            <small class="truncate text-[0.6875rem] text-muted tabular-nums">
              {stampLabel(c.created_at, todoClock.today, todoPrefs.timeFormat)}{c.edited ? ' · edited' : ''}
            </small>
            <IconButton
              icon={Ellipsis}
              label="Comment actions"
              size="xs"
              aria-haspopup="menu"
              onclick={(e) => openMenu(c, e.currentTarget)}
              class={reveal}
            />
          </div>
          <div class="mt-0.5 min-w-0 [overflow-wrap:anywhere] whitespace-pre-wrap empty:hidden">{#if c.body}<MarkdownInline source={c.body} />{/if}</div>
          <AttachmentStrip ownerKind="comment" ownerId={c.id} inline class="mt-1.5" />
        {/if}
      </div>
    {/each}
  {/if}

  <!-- The left padding is the column's own plus the indent the section has under the title. -->
  <div {@attach dockWhen(dock)} class={dock ? 'bg-pop pt-1.5 pr-6 pb-4 pl-13.5' : 'mt-1.5'}>
    <div use:takesFiles={() => pending} class="rounded-sm data-dropping:outline-2 data-dropping:outline-accent">
      {#if expanded}
        <div class="flex flex-col rounded-sm border border-line-strong">
          <PendingFiles {pending} class="px-3 pt-2.5" />
          <AutoTextarea
            bind:ref={composer}
            bind:value={draft}
            label="Comment"
            placeholder="Comment"
            maxlength={5000}
            multiline
            data-bare
            maxHeight={160}
            class="min-h-12 min-w-0 px-3 pt-2.5 pb-1 text-[0.8125rem] leading-normal"
            onkeydown={(e) => {
              const act = composerKey({ key: e.key, shift: e.shiftKey, composing: e.isComposing });
              if (act === 'send') {
                e.preventDefault();
                void send();
              } else if (act === 'collapse') {
                e.preventDefault();
                e.stopPropagation();
                leave();
              }
            }}
          />
          <div class="flex items-center justify-between px-1.5 pb-1.5">
            <AttachButton {pending} size="sm" />
            <div class="flex items-center gap-2">
              <IconButton
                icon={X}
                label="Cancel"
                shortcut="Esc"
                variant="quiet"
                size="xs"
                class="rounded-chip! bg-active text-ink!"
                onpointerdown={keepFocus}
                onclick={leave}
              />
              <IconButton
                icon={ArrowUp}
                label="Send"
                shortcut="↵"
                variant="solid"
                size="sm"
                aria-disabled={!canSend}
                class="rounded-chip! {canSend ? '' : 'opacity-50'}"
                onpointerdown={keepFocus}
                onclick={() => void send()}
              />
            </div>
          </div>
        </div>
      {:else}
        <div class="flex min-h-9 w-[430px] max-w-full items-center rounded-full border border-hairline bg-hover pr-1 pl-4">
          <button
            bind:this={pill}
            type="button"
            aria-label="Add a comment"
            onclick={() => void focusComposer()}
            class="min-h-9 flex-1 cursor-text text-left text-[0.8125rem] text-faint transition-colors duration-(--dur) ease-out hover:text-muted"
          >
            Comment
          </button>
          <AttachButton {pending} size="sm" />
        </div>
      {/if}
    </div>
  </div>
</section>

<Menu bind:open={menuOpen} anchor={menuAnchor} items={actions} label="Comment actions" returnFocus={root} />

<UnsavedDialog
  todo
  open={asking}
  overSheet
  title="Post this comment?"
  body="This comment hasn't been posted yet."
  saveLabel="Post"
  cancelLabel="Keep editing"
  onsave={() => void answerPost()}
  ondiscard={() => {
    asking = false;
    collapse(true);
  }}
  oncancel={() => {
    asking = false;
    void tick().then(() => composer?.focus({ preventScroll: true }));
  }}
/>
