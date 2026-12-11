<!--
  TaskCommentsFold: the phone Task sheet's Comments. A plain "Comments N" row with a chevron folds
  and unfolds; it starts folded. Unfolded it shows the newest comment as a card (three lines, its
  time) and a centred accent "Show all". Until the Comments sheet exists, "Show all" (and a tap on the
  card, or the pinned "Add a comment" box) opens the full list with its composer in place.
-->
<script lang="ts">
  import { createQuery } from '@tanstack/svelte-query';
  import ChevronDown from '~icons/lucide/chevron-down';
  import ChevronUp from '~icons/lucide/chevron-up';
  import MarkdownInline from '../../lib/ui/MarkdownInline.svelte';
  import CommentsSection from './CommentsSection.svelte';
  import { todoClock } from './clock.svelte';
  import { stampLabel } from './dates';
  import { todoPrefs } from './prefs.svelte';
  import { commentsQuery } from './queries';
  import { type CommentsMode, commentsSummary } from './task-edit-view';

  interface Props {
    taskId: string;
    mode?: CommentsMode;
  }
  let { taskId, mode = $bindable('folded') }: Props = $props();

  const comments = createQuery(() => commentsQuery(taskId));
  const summary = $derived(commentsSummary(comments.data ?? []));
  let section = $state<ReturnType<typeof CommentsSection> | null>(null);

  /** Opens the full list and puts the cursor in its composer. */
  export function composeComment() {
    mode = 'all';
    // The section mounts on this change; focus once it has.
    queueMicrotask(() => requestAnimationFrame(() => section?.focusComposer()));
  }

  function toggle() {
    if (mode !== 'folded') mode = 'folded';
    else if (summary.count === 0) composeComment();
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
    <span class="font-normal text-muted tabular-nums">{summary.count}</span>
    {#if mode === 'folded'}<ChevronDown class="size-4 text-muted" />{:else}<ChevronUp class="size-4 text-muted" />{/if}
  </button>
  {#if mode === 'newest' && summary.newest}
    <button
      type="button"
      onclick={() => (mode = 'all')}
      class="mb-0.5 block min-h-14 w-full cursor-pointer rounded-md border border-line bg-surface-2 p-4 text-left shadow-card"
    >
      <span class="line-clamp-3 block font-content text-base [overflow-wrap:anywhere] whitespace-pre-wrap">
        <MarkdownInline source={summary.newest.body} />
      </span>
      <span class="mt-1 block text-xs text-muted tabular-nums">
        {stampLabel(summary.newest.created_at, todoClock.today, todoPrefs.timeFormat)}{summary.newest.edited ? ' · edited' : ''}
      </span>
    </button>
    {#if summary.showAll}
      <button
        type="button"
        onclick={() => (mode = 'all')}
        class="flex min-h-11 w-full cursor-pointer items-center justify-center rounded-md border border-line bg-surface-2 p-3 text-base font-medium text-accent shadow-card"
      >
        Show all
      </button>
    {/if}
  {:else if mode === 'all'}
    <div class="px-2">
      <CommentsSection bind:this={section} {taskId} hideHeading />
    </div>
  {/if}
</section>
