<!--
  ListDoneSection: the completed Tasks under a List (and, on Mac and web, the Inbox), as the
  Done-in-Lists Setting says (Today's are always all shown: what was done today). Tasks done today (or all, with "All shown") sit struck through after
  the list; the rest wait behind a fold: "Done earlier · N" after "Today shown", or "Done · N" with
  "All folded". A done Task's diamond brings it back. On Mac and web the rows are greyed and drawn
  `COMPLETED_PAGE` at a time, each part with its own "Show more"; `moreShown` / `moreFolded` say a
  part has older rows still unloaded (`onmore` fetches them), and an unloaded fold shows no count.
-->
<script lang="ts">
  import ChevronDown from '~icons/lucide/chevron-down';
  import ChevronRight from '~icons/lucide/chevron-right';
  import type { ListDone, Task, TodoList } from '../../lib/ipc/bindings';
  import { viewport } from '../../lib/viewport.svelte';
  import { COMPLETED_PAGE, doneSection } from './completed';
  import { tickTask, untickTask } from './task-actions';
  import TaskRow from './TaskRow.svelte';

  interface Props {
    done: ListDone;
    /** `done.shown` has older rows still unloaded. */
    moreShown?: boolean;
    /** `done.folded` has older rows still unloaded. */
    moreFolded?: boolean;
    /** Asks for more of the unloaded rows. */
    onmore?: () => void;
    /** For a view that mixes Lists (Today): each row then names its List, or "Inbox". */
    lists?: ReadonlyMap<string, TodoList>;
  }
  let { done, moreShown = false, moreFolded = false, onmore, lists }: Props = $props();

  let open = $state(false);
  // The phone draws every row, as it always has.
  const first = () => (viewport.isPhone ? Number.POSITIVE_INFINITY : COMPLETED_PAGE);
  let shownLimit = $state(first());
  let foldedLimit = $state(first());
  const view = $derived(doneSection({ done, moreShown, moreFolded, shownLimit, foldedLimit, open }));

  // Draw what is already here first; ask for older rows once that runs out.
  function showMoreShown() {
    if (done.shown.length <= shownLimit) onmore?.();
    shownLimit += COMPLETED_PAGE;
  }
  function showMoreFolded() {
    if (done.folded.length <= foldedLimit) onmore?.();
    foldedLimit += COMPLETED_PAGE;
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

{#snippet showMore(onclick: () => void)}
  <button
    type="button"
    {onclick}
    class="w-full cursor-pointer rounded-sm px-2 py-1.5 text-left text-xs text-faint transition-colors duration-(--dur) ease-out hover:bg-hover hover:text-muted"
  >
    Show more
  </button>
{/snippet}

{#if view.shown.length > 0 || view.moreShownRows || view.fold}
  <section aria-label="Done" class="mt-3 desktop:mt-0">
    {#each view.shown as task (task.id)}
      {@render row(task)}
    {/each}
    {#if view.moreShownRows}{@render showMore(showMoreShown)}{/if}
    {#if view.fold}
      <button
        type="button"
        aria-expanded={open}
        onclick={() => (open = !open)}
        class="flex w-full cursor-pointer items-center gap-1.5 rounded-sm px-2 py-1.5 text-left text-xs text-faint transition-colors
          duration-(--dur) ease-out hover:bg-hover hover:text-muted"
      >
        {#if open}<ChevronDown class="size-3.5" />{:else}<ChevronRight class="size-3.5" />{/if}
        {view.fold.label}{#if view.fold.count !== null}&nbsp;· <span class="tabular-nums">{view.fold.count}</span>{/if}
      </button>
      {#each view.folded as task (task.id)}
        {@render row(task)}
      {/each}
      {#if view.moreFoldedRows}{@render showMore(showMoreFolded)}{/if}
    {/if}
  </section>
{/if}
