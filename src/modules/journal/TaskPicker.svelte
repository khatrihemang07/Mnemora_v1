<!--
  TaskPicker: "Comment on a task" in the writing box. A popover over the box listing the open Tasks
  (today's and overdue ones first, Todo's rules), narrowed as you type. ↑ ↓ move, Enter picks, Esc
  closes. It says so when nothing matches or the list cannot load (with a retry).
-->
<script lang="ts">
  import { untrack } from 'svelte';
  import type { CommentTaskRef } from '../../lib/router';
  import ErrorBanner from '../../lib/ui/ErrorBanner.svelte';
  import Input from '../../lib/ui/Input.svelte';
  import Popover from '../../lib/ui/Popover.svelte';
  import type { CommentTarget } from './comment-mode';
  import type { CommentMode } from './comment-mode.svelte';
  import { pickerStatus, stepPicker } from './task-picker';

  let {
    open = $bindable(false),
    anchor,
    mode,
    today,
    onpick,
    onclosed,
  }: {
    open?: boolean;
    anchor: HTMLElement | null;
    mode: CommentMode;
    today: string;
    onpick: (task: CommentTarget) => void;
    /** The popover closed (focus goes back to the box). */
    onclosed?: () => void;
  } = $props();

  let query = $state('');
  let tasks = $state<CommentTaskRef[]>([]);
  let loading = $state(false);
  let loadError = $state<unknown>(null);
  let index = $state(0);
  let field = $state<HTMLInputElement | null>(null);
  let rowEls: (HTMLElement | undefined)[] = [];

  const rows = $derived(mode.pickerRows(tasks, query, today));
  const status = $derived(
    pickerStatus({ loading, failed: loadError !== null, query, rows: rows.length }),
  );

  async function load() {
    loading = true;
    loadError = null;
    try {
      tasks = await mode.openTasks();
    } catch (e) {
      loadError = e;
    } finally {
      loading = false;
    }
  }

  // Each opening starts with an empty search and the first row, and reads the list again.
  $effect(() => {
    if (!open) return;
    untrack(() => {
      query = '';
      index = 0;
      void load();
    });
  });

  // The highlight follows the arrow keys: scroll it into view so Enter never picks an unseen row.
  $effect(() => {
    rowEls[index]?.scrollIntoView({ block: 'nearest' });
  });

  function pick(task: CommentTaskRef) {
    open = false;
    onpick({ id: task.id, title: task.title });
  }

  function onkeydown(e: KeyboardEvent) {
    const action = stepPicker(index, e.key, rows.length);
    if (action === null) return;
    e.preventDefault();
    e.stopPropagation();
    if (action === 'close') open = false;
    else if (action === 'pick') {
      const row = rows[index];
      if (row) pick(row);
    } else index = action.index;
  }

  /** The due date's word in the row: overdue, today, or nothing (later days show no word). */
  const dueWord = (t: CommentTaskRef): string =>
    t.due === null || t.due > today ? '' : t.due < today ? 'Overdue' : 'Today';
</script>

<Popover
  bind:open
  {anchor}
  label="Pick a task to comment on"
  side="top"
  align="start"
  bare
  capHeight
  restoreFocus={() => onclosed?.()}
>
  <!-- Capped to the room above the box (a phone's keyboard takes most of it): the list scrolls, the field stays. -->
  <div class="flex min-h-0 w-[min(24rem,88vw)] flex-col gap-2 p-2">
    <Input
      bind:ref={field}
      bind:value={query}
      label="Find a task"
      placeholder="Find a task…"
      oninput={() => (index = 0)}
      {onkeydown}
    />
    {#if status === 'failed'}
      <ErrorBanner error={loadError} message="Couldn't load your tasks" onretry={() => void load()} />
    {:else if status === 'loading'}
      <p class="px-1 py-2 text-sm text-muted">Loading your tasks…</p>
    {:else if status === 'no-match'}
      <p class="px-1 py-2 text-sm text-muted">No open task matches “{query.trim()}”.</p>
    {:else if status === 'empty'}
      <p class="px-1 py-2 text-sm text-muted">No open tasks.</p>
    {:else}
      <ul role="listbox" aria-label="Open tasks" class="flex max-h-[40vh] min-h-0 flex-col overflow-y-auto">
        {#each rows as row, i (row.id)}
          <li role="presentation">
            <button
              bind:this={rowEls[i]}
              type="button"
              role="option"
              aria-selected={i === index}
              class="flex w-full min-w-0 items-baseline gap-2 rounded-sm px-2 py-1.5 text-left text-sm break-words
                {i === index ? 'bg-accent-soft' : ''}"
              onmouseenter={() => (index = i)}
              onclick={() => pick(row)}
            >
              <span class="min-w-0 flex-1 break-words">{row.title}</span>
              {#if dueWord(row)}<span class="shrink-0 text-xs text-muted">{dueWord(row)}</span>{/if}
            </button>
          </li>
        {/each}
      </ul>
    {/if}
  </div>
</Popover>
