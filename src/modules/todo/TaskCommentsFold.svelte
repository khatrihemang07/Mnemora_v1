<!--
  TaskCommentsFold: the phone Task sheet's Comments. A plain "Comments N" row with a chevron folds
  and unfolds; it starts folded. Unfolded it shows the newest comment as a card (three lines, its
  time) and a centred teal "Show all". "Show all" and a tap on the card ask the host (`onopen`) for
  the Comments sheet (the card also shows the Comment's thumbnails, up to four); with no comments the heading opens it too, with the cursor in the composer.
-->
<script lang="ts">
  import { createQuery } from '@tanstack/svelte-query';
  import ChevronDown from '~icons/lucide/chevron-down';
  import ChevronUp from '~icons/lucide/chevron-up';
  import AttachmentStrip from '../../lib/ui/AttachmentStrip.svelte';
  import MarkdownInline from '../../lib/ui/MarkdownInline.svelte';
  import { todoClock } from './clock.svelte';
  import { stampLabel } from './dates';
  import { todoPrefs } from './prefs.svelte';
  import { commentsQuery } from './queries';
  import { type CommentsMode, commentsSummary } from './task-edit-view';

  interface Props {
    taskId: string;
    mode?: CommentsMode;
    /** Open the Comments sheet; `focus` puts the cursor in its composer. */
    onopen: (focus: boolean) => void;
  }
  let { taskId, mode = $bindable('folded'), onopen }: Props = $props();

  const comments = createQuery(() => commentsQuery(taskId));
  const summary = $derived(commentsSummary(comments.data ?? []));

  function toggle() {
    if (mode !== 'folded') mode = 'folded';
    else if (summary.count === 0) onopen(true);
    else mode = 'newest';
  }
</script>

<section aria-label="Comments" class="mx-2 mt-3.5 mb-2.5">
  <button
    type="button"
    aria-expanded={mode !== 'folded'}
    onclick={toggle}
    class="flex min-h-13 w-full cursor-pointer items-center gap-2 px-4 text-left text-md font-medium text-ink"
  >
    <span class="font-content">Comments</span>
    <span class="flex-1 font-normal text-muted tabular-nums">{summary.count}</span>
    {#if mode === 'folded'}<ChevronDown class="size-4 text-muted" />{:else}<ChevronUp class="size-4 text-muted" />{/if}
  </button>
  {#if mode === 'newest' && summary.newest}
    <div class="mb-0.5 rounded-md border border-line bg-surface-2 shadow-card">
      <button
        type="button"
        onclick={() => onopen(false)}
        class="block min-h-14 w-full cursor-pointer p-4 text-left"
      >
        {#if summary.newest.body}
          <span class="line-clamp-3 block font-content text-base [overflow-wrap:anywhere] whitespace-pre-wrap">
            <MarkdownInline source={summary.newest.body} />
          </span>
        {/if}
        <span class="mt-1 block text-xs text-muted tabular-nums">
          {stampLabel(summary.newest.created_at, todoClock.today, todoPrefs.timeFormat)}{summary.newest.edited ? ' · edited' : ''}
        </span>
      </button>
      <AttachmentStrip ownerKind="comment" ownerId={summary.newest.id} limit={4} class="px-4 pb-4" />
    </div>
    {#if summary.showAll}
      <button
        type="button"
        onclick={() => onopen(false)}
        class="flex min-h-11 w-full cursor-pointer items-center justify-center rounded-md border border-line bg-surface-2 p-3 text-base font-medium text-hue-todo shadow-card"
      >
        Show all
      </button>
    {/if}
  {/if}
</section>
