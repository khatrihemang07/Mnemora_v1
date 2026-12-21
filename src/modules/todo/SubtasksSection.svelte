<!--
  SubtasksSection: a Task's Sub-tasks in its sheet (ADR 0029).

  Desktop (the Task modal): a header row, ▾/▸ fold · "Sub-tasks" · a small progress ring with "1/4" ·
  "Hide completed" (or "Show completed") as a text button at the right, remembered per Task on this
  device (`subtaskPrefs`). Under it the direct Sub-tasks as `TaskRow`s (the list's hover icons, ⠿ drag,
  hairlines, done ones greyed and struck through; clicking one swaps the modal to it), then "+ Add
  sub-task" as the last row (muted, an accent circle on hover; with none it is the whole section). It
  opens the bordered composer (`NewTaskRow`, CaptureBox `composer`): "Task name", a List chip locked to
  the parent's List, Date, Priority, × and ↑. The composer stays open after each add: the box clears,
  the new row flashes (`flash-todo`, none under reduced motion) and a toast "Task added to <List>" offers
  Open. Esc or × closes it, asking first when something is typed.

  Phone: a card of the sheet's stack. A heading "Sub-tasks 1/3" with a + and a chevron that folds the
  list, then the direct Sub-tasks as rows (a checkbox, the title, its date): ticking one is the same as
  on a list, and tapping the title opens that Sub-task's own sheet. With none, the section is one "+ Add
  sub-task" row. The + and the row open the Quick add card set to this Task (`quickAdd.openSubtask`),
  which stays open for the next one; Esc or Back closes it.
-->
<script lang="ts">
  import { createQuery } from '@tanstack/svelte-query';
  import { onDestroy } from 'svelte';
  import ChevronDown from '~icons/lucide/chevron-down';
  import ChevronRight from '~icons/lucide/chevron-right';
  import ChevronUp from '~icons/lucide/chevron-up';
  import Plus from '~icons/lucide/plus';
  import type { Task } from '../../lib/ipc/bindings';
  import IconButton from '../../lib/ui/IconButton.svelte';
  import MarkdownInline from '../../lib/ui/MarkdownInline.svelte';
  import TaskCheckbox from '../../lib/ui/TaskCheckbox.svelte';
  import { viewport } from '../../lib/viewport.svelte';
  import { todoClock } from './clock.svelte';
  import { WHEN_TONE_TEXT, whenLook } from './dates';
  import NewTaskRow from './NewTaskRow.svelte';
  import { plainTitle } from './notes';
  import { quickAdd } from './quick-add.svelte';
  import { childrenQuery } from './queries';
  import { hideCompletedLabel, progressRing, visibleSubtasks } from './subtask-block';
  import { subtaskPrefs } from './subtask-prefs.svelte';
  import { tickTask, untickTask } from './task-actions';
  import { announceTaskAdded } from './task-actions';
  import { taskSheet } from './task-sheet.svelte';
  import TaskRow from './TaskRow.svelte';
  import { priorityTone } from './tasks';

  let { parent }: { parent: Pick<Task, 'id' | 'title' | 'list_id'> } = $props();

  const kids = createQuery(() => childrenQuery(parent.id));
  const rows = $derived(kids.data ?? []);
  const done = $derived(rows.filter((t) => t.state !== 'open').length);
  let folded = $state(false);

  const phone = $derived(viewport.isPhone);
  const add = () => quickAdd.openSubtask({ id: parent.id, title: parent.title });
  const toneOf = (t: Task) =>
    t.state === 'open' && t.priority < 4
      ? priorityTone(t.priority)
      : t.state === 'open' && t.due_date !== null && t.due_date < todoClock.today
        ? 'overdue'
        : 'plain';

  // --- Desktop ---------------------------------------------------------------------------------
  const hideCompleted = $derived(subtaskPrefs.hidden(parent.id));
  const shown = $derived(visibleSubtasks(rows, hideCompleted));
  const RING_R = 6;
  const ring = $derived(progressRing(done, rows.length, RING_R));
  /** The Sub-task just added, whose row flashes. */
  let flashId = $state<string | null>(null);
  let flashTimer: ReturnType<typeof setTimeout> | undefined;
  onDestroy(() => clearTimeout(flashTimer));

  function added(task: Task, where: string) {
    flashId = task.id;
    clearTimeout(flashTimer);
    flashTimer = setTimeout(() => (flashId = null), 700);
    announceTaskAdded(task, where, (id) => taskSheet.open(id, 'modal'));
  }
</script>

{#if !phone}
  {#if !kids.isPending}
    <section aria-label="Sub-tasks" class="flex flex-col">
      {#if rows.length > 0}
        <div class="flex min-h-8 items-center gap-2">
          <button
            type="button"
            aria-expanded={!folded}
            onclick={() => (folded = !folded)}
            class="-ml-1 flex min-h-8 cursor-pointer items-center gap-1 rounded-sm pr-1 pl-0.5 text-sm font-medium text-ink"
          >
            {#if folded}<ChevronRight class="size-4 text-muted" />{:else}<ChevronDown class="size-4 text-muted" />{/if}
            <span class="font-content">Sub-tasks</span>
          </button>
          <span class="inline-flex items-center gap-1.5 text-xs text-muted tabular-nums" aria-label="{done} of {rows.length} done">
            <svg viewBox="0 0 16 16" class="size-4 -rotate-90" aria-hidden="true">
              <circle cx="8" cy="8" r={RING_R} fill="none" stroke-width="2" class="stroke-line-strong" />
              <circle
                cx="8"
                cy="8"
                r={RING_R}
                fill="none"
                stroke-width="2"
                stroke-linecap="round"
                stroke-dasharray="{ring.filled} {ring.circumference}"
                class="stroke-hue-todo transition-[stroke-dasharray] duration-(--dur) ease-out"
              />
            </svg>
            {done}/{rows.length}
          </span>
          <span class="flex-1"></span>
          {#if done > 0 || hideCompleted}
            <button
              type="button"
              onclick={() => subtaskPrefs.set(parent.id, !hideCompleted)}
              class="min-h-8 cursor-pointer rounded-sm px-1.5 text-xs text-muted transition-colors duration-(--dur) ease-out hover:text-ink"
            >
              {hideCompletedLabel(hideCompleted)}
            </button>
          {/if}
        </div>
      {/if}
      {#if !folded}
        <!-- A group of its own for the drag: the rows reorder among themselves, and nothing behind the modal takes the drop. -->
        <div data-task-group data-adopt="[]" data-indent="off" class="flex flex-col [&_.cursor-grab]:-left-5!">
          {#each shown as t (t.id)}
            <div class="rounded-sm {flashId === t.id ? 'flash-todo' : ''}">
              <TaskRow task={t} ontick={tickTask} onuntick={untickTask} draggable dateView inline nested via="modal" />
            </div>
          {/each}
          <div data-group-end>
            <NewTaskRow label="Add sub-task" parentId={parent.id} listId={parent.list_id} onadded={added} />
          </div>
        </div>
      {/if}
    </section>
  {/if}
{:else if rows.length === 0}
  {#if !kids.isPending}
    <button
      type="button"
      onclick={add}
      class="flex min-h-13 w-full cursor-pointer items-center gap-2 rounded-md border border-line bg-surface-2 px-4 text-left text-md text-muted shadow-card transition-colors duration-(--dur) ease-out hover:text-ink active:bg-active"
    >
      <Plus class="size-5" />Add sub-task
    </button>
  {/if}
{:else}
  <section aria-label="Sub-tasks" class="rounded-md border border-line bg-surface-2 py-1 shadow-card">
    <div class="flex min-h-12 items-center gap-1 pr-1 pl-4">
      <button
        type="button"
        aria-expanded={!folded}
        onclick={() => (folded = !folded)}
        class="flex min-h-8 flex-1 cursor-pointer items-center gap-2 text-left text-md font-medium text-ink"
      >
        <span class="font-content">Sub-tasks</span>
        <span class="font-normal text-muted tabular-nums">{done}/{rows.length}</span>
        <span class="flex-1"></span>
        {#if folded}<ChevronDown class="mr-1 size-4 text-muted" />{:else}<ChevronUp class="mr-1 size-4 text-muted" />{/if}
      </button>
      <IconButton icon={Plus} label="Add sub-task" size="md" onclick={add} />
    </div>
    {#if !folded}
      <ul class="flex flex-col">
        {#each rows as t (t.id)}
          {@const look = t.due_date ? whenLook(t.due_date, todoClock.today) : null}
          <li class="flex min-h-12 items-start gap-2.5 px-4 py-2">
            <TaskCheckbox
              checked={t.state !== 'open'}
              wont={t.state === 'wont'}
              label={t.state === 'open' ? `Complete ${plainTitle(t.title)}` : `Reopen ${plainTitle(t.title)}`}
              tone={toneOf(t)}
              onchange={() => void (t.state === 'open' ? tickTask(t) : untickTask(t))}
              class="mt-px"
            />
            <button
              type="button"
              aria-label="Open {plainTitle(t.title)}"
              onclick={() => taskSheet.open(t.id, 'modal')}
              class="flex min-w-0 flex-1 cursor-pointer items-baseline gap-2 text-left"
            >
              <span
                class="min-w-0 flex-1 font-content leading-[1.45] [overflow-wrap:anywhere] {t.state === 'open'
                  ? ''
                  : t.state === 'wont'
                    ? 'text-faint line-through'
                    : 'text-muted line-through'}"
              >
                <MarkdownInline source={t.title} />
              </span>
              {#if look && t.state === 'open'}
                <span class="shrink-0 text-xs {look.tone === 'far' ? 'text-faint' : WHEN_TONE_TEXT[look.tone]}">{look.label}</span>
              {/if}
            </button>
          </li>
        {/each}
      </ul>
    {/if}
  </section>
{/if}
