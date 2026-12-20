<!--
  CommentsSection: a Task's Comments in the sheet, oldest first, with a composer under them.
  Comments take inline Markdown marks (bold, italic, code, links). Hover (always on a phone) shows
  edit and delete (Tab stops once per Comment, then steps through them; ↵ on the Comment edits it); Enter posts or saves and Shift+Enter adds a line break; Esc cancels an edit, an edited comment says "edited".
  Deleting is at once with Undo. Comments belong to the current occurrence of a repeating Task.
  The list reloads from Rust after every change. `hideHeading` leaves out the "Comments N" heading (the phone
  Task sheet draws its own); `focusComposer()` puts the cursor in the composer.
-->
<script lang="ts">
  import { createQuery } from '@tanstack/svelte-query';
  import { tick } from 'svelte';
  import MessageSquare from '~icons/lucide/message-square';
  import Pencil from '~icons/lucide/pencil';
  import Trash2 from '~icons/lucide/trash-2';
  import type { Comment } from '../../lib/ipc/bindings';
  import { rowStops } from '../../lib/row-stops';
  import IconButton from '../../lib/ui/IconButton.svelte';
  import AutoTextarea from '../../lib/ui/AutoTextarea.svelte';
  import MarkdownInline from '../../lib/ui/MarkdownInline.svelte';
  import { stampLabel } from './dates';
  import { todoClock } from './clock.svelte';
  import { todoPrefs } from './prefs.svelte';
  import { deleteCommentWithUndo, postComment, saveCommentEdit } from './comment-actions';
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

  async function post() {
    const body = draft.trim();
    if (!body) return;
    if (await postComment(taskId, body)) draft = '';
  }

  async function startEdit(c: Comment) {
    editingId = c.id;
    editText = c.body;
    await tick();
    editField?.focus();
  }

  async function saveEdit() {
    const id = editingId;
    if (id === null) return;
    editingId = null;
    const body = editText.trim();
    const was = list.find((c) => c.id === id);
    if (!body || body === was?.body) return;
    await saveCommentEdit(id, body);
  }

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
        <AutoTextarea
          bind:ref={editField}
          bind:value={editText}
          label="Edit comment"
          maxlength={5000}
          multiline
          class="{frame} col-span-2"
          onkeydown={(e) => {
            if (e.key === 'Enter' && !e.shiftKey && !e.isComposing) {
              e.preventDefault();
              void saveEdit();
            } else if (e.key === 'Escape') {
              e.preventDefault();
              e.stopPropagation();
              editingId = null;
            }
          }}
          onblur={() => void saveEdit()}
        />
      {:else}
        <div class="min-w-0 [overflow-wrap:anywhere] whitespace-pre-wrap"><MarkdownInline source={c.body} /></div>
        <div class="row-span-2 col-start-2 row-start-1 flex items-start gap-0.5">
          <IconButton icon={Pencil} label="Edit comment" size="xs" onclick={() => void startEdit(c)} class="{reveal} -mt-0.5" />
          <IconButton icon={Trash2} label="Delete comment" size="xs" onclick={() => void deleteCommentWithUndo(c)} class="{reveal} -mt-0.5" />
        </div>
        <small class="text-[0.72rem] text-faint">
          {stampLabel(c.created_at, todoClock.today, todoPrefs.timeFormat)}{c.edited ? ' · edited' : ''}
        </small>
      {/if}
    </div>
  {/each}
  <AutoTextarea
    bind:ref={composer}
    bind:value={draft}
    label="Add a comment"
    placeholder="Add a comment…  (↵ to post, ⇧↵ for a new line)"
    maxlength={5000}
    multiline
    class={frame}
    onkeydown={(e) => {
      if (e.key === 'Enter' && !e.shiftKey && !e.isComposing) {
        e.preventDefault();
        void post();
      }
    }}
  />
</section>
