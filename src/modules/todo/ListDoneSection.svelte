<!--
  ListDoneSection: the completed Tasks under a List (and, on Mac and web, the Inbox), as the
  Done-in-Lists Setting says (Today's are always all shown: what was done today). Tasks done today (or all, with "All shown") sit struck through after
  the list; the rest wait behind a fold: "Done earlier · N" after "Today shown", or "Done · N" with
  "All folded". A done Task's diamond brings it back. On Mac and web the rows are greyed and drawn
  `COMPLETED_PAGE` at a time behind "Show more"; `hasMore` says older ones are still unloaded
  (`onmore` fetches them), and the fold then shows no count.
-->
<script lang="ts">
  import ChevronDown from '~icons/lucide/chevron-down';
  import ChevronRight from '~icons/lucide/chevron-right';
  import type { ListDone, Task, TodoList } from '../../lib/ipc/bindings';
  import { viewport } from '../../lib/viewport.svelte';
  import { COMPLETED_PAGE, pageCompleted } from './completed';
  import { tickTask, untickTask } from './task-actions';
  import TaskRow from './TaskRow.svelte';

  interface Props {
    done: ListDone;
    hasMore?: boolean;
    onmore?: () => void;
    /** For a view that mixes Lists (Today): each row then names its List, or "Inbox". */
    lists?: ReadonlyMap<string, TodoList>;
  }
  let { done, hasMore = false, onmore, lists }: Props = $props();

  let open = $state(false);
  let limit = $state(COMPLETED_PAGE);
  const label = $derived(done.mode === 'folded' ? 'Done' : 'Done earlier');
  /** The phone draws every row, as it always has. */
  const cap = $derived(viewport.isPhone ? Number.POSITIVE_INFINITY : limit);
  const shown = $derived(pageCompleted(done.shown, cap));
  const folded = $derived(pageCompleted(done.folded, cap));
  const folds = $derived(done.folded.length > 0 || (hasMore && done.mode !== 'shown'));
  const more = $derived(shown.more || (open && folded.more) || (hasMore && (open || done.mode === 'shown')));

  function showMore() {
    // Draw what is already here first; ask for older days once that runs out.
    if (!shown.more && !folded.more && hasMore) onmore?.();
    limit += COMPLETED_PAGE;
  }
</script>

{#snippet row(task: Task)}
  <TaskRow
    {task}
    ontick={tickTask}
    onuntick={untickTask}
    completed
    list={task.list_id ? (lists?.get(task.list_id) ?? null) : null}
    listed={lists !== undefined}
  />
{/snippet}

{#if done.shown.length > 0 || folds || more}
  <section aria-label="Done" class="mt-3 desktop:mt-0">
    {#each shown.rows as task (task.id)}
      {@render row(task)}
    {/each}
    {#if folds}
      <button
        type="button"
        aria-expanded={open}
        onclick={() => (open = !open)}
        class="flex w-full cursor-pointer items-center gap-1.5 rounded-sm px-2 py-1.5 text-left text-xs text-faint transition-colors
          duration-(--dur) ease-out hover:bg-hover hover:text-muted"
      >
        {#if open}<ChevronDown class="size-3.5" />{:else}<ChevronRight class="size-3.5" />{/if}
        {label}{#if !hasMore}&nbsp;· <span class="tabular-nums">{done.folded.length}</span>{/if}
      </button>
      {#if open}
        {#each folded.rows as task (task.id)}
          {@render row(task)}
        {/each}
      {/if}
    {/if}
    {#if more}
      <button
        type="button"
        onclick={showMore}
        class="w-full cursor-pointer rounded-sm px-2 py-1.5 text-left text-xs text-faint transition-colors duration-(--dur) ease-out hover:bg-hover hover:text-muted"
      >
        Show more
      </button>
    {/if}
  </section>
{/if}
