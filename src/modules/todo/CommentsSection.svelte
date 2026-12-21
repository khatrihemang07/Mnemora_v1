<!--
  CommentsSection: a Task's Comments in the desktop Task modal (the phone has CommentsSheet), oldest
  first. With Comments, a fold header "▾ Comments n" (like Sub-tasks'); each Comment is a muted time
  ("Today 8:11 AM", "12 Dec 12:30 PM", then "· edited"), its text (inline Markdown), image Attachments as
  inline thumbnails (up to about 220px wide) and other files as chips. No avatar, no name. Hover (or
  focus) shows a ⋯ at the top right: Edit, Copy, Delete (at once, with Undo). Tab stops once per Comment,
  then steps through its buttons; ↵ on the Comment edits it. Editing is in place: ↵ saves, ⇧↵ adds a line,
  Esc cancels, clicking away or closing the Task saves it, files included; an edited Comment says "edited".
  Comments belong to the current occurrence of a repeating Task. The list reloads from Rust after every change.

  The composer is one line, a rounded pill "Comment" with 📎 at its right, until it is clicked or C is
  pressed (`focusComposer()`); then it is a bordered box: a multi-line "Comment" field and, under it, 📎 at
  the left, × (cancel) and a filled ↑ (send, off while empty) at the right. ↵ posts and keeps the box
  open with the cursor in it, ⇧↵ adds a line, Esc or × collapses it, asking Post / Discard / Keep editing
  first when something is typed or attached. Files pasted, dropped or picked join the new Comment.
  With Comments the composer is pinned to the bottom of the main column (`pinsComposer`),
  in a strip under it (`dock`, outside the scroller, so it never covers the last Comment) with a fade above it; a posted Comment scrolls into view above it.
-->
<script lang="ts">
  import { createQuery } from '@tanstack/svelte-query';
  import { onDestroy, tick } from 'svelte';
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
  import { canSendComment, columnOverflows, composerKey, leaveDecision, pinsComposer } from './comment-composer';
  import { copyComment, deleteCommentWithUndo, postComment, saveCommentEdit } from './comment-actions';
  import { stampLabel } from './dates';
  import { todoPrefs } from './prefs.svelte';
  import { commentsQuery } from './queries';

  /** `dock` is the strip under the modal's scroller: with Comments the composer moves into it. */
  let { taskId, dock = null }: { taskId: string; dock?: HTMLElement | null } = $props();

  const comments = createQuery(() => commentsQuery(taskId));
  const list = $derived(comments.data ?? []);
  /** The main column's content is taller than the column (it scrolls); watched while a `dock` exists. */
  let overflows = $state(false);
  const pinned = $derived(pinsComposer(list.length, overflows));

  let folded = $state(false);
  let draft = $state('');
  let composer = $state<HTMLTextAreaElement | null>(null);
  let pill = $state<HTMLButtonElement | null>(null);
  let root = $state<HTMLElement | null>(null);
  let open = $state(false);
  let asking = $state(false);
  let scrollToNew = false;

  let editingId = $state<string | null>(null);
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
    composer?.scrollIntoView({ block: 'nearest' });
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

  // A Comment just posted: once the list has it, bring it into view above the pinned composer.
  $effect(() => {
    void list.length;
    if (!scrollToNew) return;
    scrollToNew = false;
    void tick().then(() => {
      const rows = root?.querySelectorAll('[data-comment]');
      rows?.[rows.length - 1]?.scrollIntoView({
        block: 'nearest',
        behavior: prefersReducedMotion() ? 'auto' : 'smooth',
      });
    });
  });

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
  /** Image thumbnails read as pictures here, not as the 64px tiles: styled from outside the strip. */
  const inlineThumbs =
    '[&_button:has(img)]:size-auto [&_button:has(img)]:max-w-55 [&_img]:size-auto [&_img]:max-h-56 [&_img]:max-w-55';
  /** Moves the composer into `target` (the strip under the scroller) and back when it lets go. */
  const dockWhen = (target: HTMLElement | null) => (node: HTMLElement) => {
    if (!target) return;
    const home = document.createComment('');
    node.before(home);
    moveKeepingFocus(node, () => target.append(node));
    return () => moveKeepingFocus(node, () => home.replaceWith(node));
  };
  /** Moving a node blurs what it holds: the field that had focus (and its cursor) gets it back. */
  function moveKeepingFocus(node: HTMLElement, move: () => void) {
    const active = document.activeElement;
    const had = active instanceof HTMLElement && node.contains(active) ? active : null;
    const range =
      had instanceof HTMLTextAreaElement || had instanceof HTMLInputElement
        ? ([had.selectionStart, had.selectionEnd, had.selectionDirection] as const)
        : null;
    move();
    if (!had) return;
    had.focus({ preventScroll: true });
    if (range && (had instanceof HTMLTextAreaElement || had instanceof HTMLInputElement) && range[0] !== null && range[1] !== null)
      had.setSelectionRange(range[0], range[1], range[2] ?? undefined);
  }

  // With a dock, watch whether the main column scrolls: only then do Comments pin the composer.
  $effect(() => {
    const scroller = dock && root ? root.closest<HTMLElement>('[data-sheet-scroll]') : null;
    if (!scroller) {
      overflows = false;
      return;
    }
    const measure = () => {
      // The content's natural height: down to the last thing in the scroller (the composer is not in
      // it while docked), whatever the scroller's own height; scrollHeight can't say how short it is.
      const last = scroller.lastElementChild;
      const content = last
        ? last.getBoundingClientRect().bottom -
          scroller.getBoundingClientRect().top +
          scroller.scrollTop +
          parseFloat(getComputedStyle(scroller).paddingBottom)
        : 0;
      overflows = columnOverflows(content, scroller.clientHeight, pinned, dock?.offsetHeight ?? 0);
    };
    const watcher = new ResizeObserver(measure);
    watcher.observe(scroller);
    if (scroller.firstElementChild) watcher.observe(scroller.firstElementChild);
    if (dock) watcher.observe(dock);
    measure();
    return () => watcher.disconnect();
  });
  const reveal = 'opacity-0 group-hover:opacity-100 group-focus-within:opacity-100 focus-visible:opacity-100';
</script>

<section bind:this={root} aria-label="Comments" class="flex flex-col">
  {#if list.length > 0}
    <div class="flex min-h-8 items-center">
      <button
        type="button"
        aria-expanded={!folded}
        onclick={() => (folded = !folded)}
        class="-ml-1 flex min-h-8 cursor-pointer items-center gap-1 rounded-sm pr-1 pl-0.5 text-sm font-medium text-ink"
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
        class="group relative scroll-mb-24 rounded-sm py-1.5 pr-8 text-sm leading-normal"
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
          <small class="block text-xs text-muted tabular-nums">
            {stampLabel(c.created_at, todoClock.today, todoPrefs.timeFormat)}{c.edited ? ' · edited' : ''}
          </small>
          <div class="mt-0.5 min-w-0 [overflow-wrap:anywhere] whitespace-pre-wrap empty:hidden">{#if c.body}<MarkdownInline source={c.body} />{/if}</div>
          <AttachmentStrip ownerKind="comment" ownerId={c.id} class="mt-1.5 {inlineThumbs}" />
          <IconButton
            icon={Ellipsis}
            label="Comment actions"
            size="xs"
            aria-haspopup="menu"
            onclick={(e) => openMenu(c, e.currentTarget)}
            class="absolute top-1.5 right-0 {reveal}"
          />
        {/if}
      </div>
    {/each}
  {/if}

  <div
    {@attach dockWhen(pinned ? dock : null)}
    class={pinned
      ? 'bg-pop px-6 pt-1.5 pb-4 before:pointer-events-none before:absolute before:inset-x-0 before:-top-4 before:h-4 before:bg-linear-to-t before:from-pop before:to-transparent'
      : 'mt-1.5'}
  >
    <div use:takesFiles={() => pending} class="rounded-md data-dropping:outline-2 data-dropping:outline-accent">
      {#if expanded}
        <div class="flex flex-col rounded-md border border-line bg-surface focus-within:border-accent">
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
            class="min-h-12 min-w-0 px-3 pt-2.5 pb-1 text-sm leading-normal"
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
            <div class="flex items-center gap-1.5">
              <IconButton
                icon={X}
                label="Cancel"
                shortcut="Esc"
                variant="secondary"
                class="size-8! rounded-md!"
                onpointerdown={keepFocus}
                onclick={leave}
              />
              <IconButton
                icon={ArrowUp}
                label="Send"
                shortcut="↵"
                variant="solid"
                hue="--hue-todo"
                disabled={!canSend}
                class="size-8! rounded-md!"
                onpointerdown={keepFocus}
                onclick={() => void send()}
              />
            </div>
          </div>
        </div>
      {:else}
        <div class="flex min-h-9 items-center rounded-full border border-line bg-surface-2 pr-1 pl-4">
          <button
            bind:this={pill}
            type="button"
            aria-label="Add a comment"
            onclick={() => void focusComposer()}
            class="min-h-9 flex-1 cursor-text text-left text-sm text-faint transition-colors duration-(--dur) ease-out hover:text-muted"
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
