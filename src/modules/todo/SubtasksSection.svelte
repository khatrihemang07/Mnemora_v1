<!--
  SubtasksSection: a Task's Sub-tasks in its sheet (ADR 0029).

  Desktop (the Task modal): a header, ⌄/› fold · "Sub-tasks" · "1/4", with a progress ring and a bold
  "Hide completed" (or "Show completed", remembered per Task on this device, `subtaskPrefs`) once one is
  done. Under it, hairlined, the open Sub-tasks as `TaskRow`s (the list's hover icons, ⠿ drag; clicking
  one swaps the modal to it), then "+ Add sub-task", then the done ones, greyed and struck through (with
  no Sub-tasks the add row is the whole section). ↑ ↓ walk the rows as drawn. The add row opens the
  bordered composer (`NewTaskRow`, CaptureBox `composer`): "Task name", a List chip locked to the
  parent's List, Date, Priority, × and ↑. It stays open after each add: the box clears, the new row is
  outlined for a moment with its hover icons (`flash-todo`) and a toast "Task added to <List>" offers
  Open. Esc or × closes it, asking first when something is typed; the focus ring then lands on the
  Sub-task added last.

  Phone: a card of the sheet's stack. A heading "Sub-tasks 1/3" with a + and a chevron that folds the
  list, then the direct Sub-tasks as rows (a checkbox, the title, its date): ticking one is the same as
  on a list, and tapping the title opens that Sub-task's own sheet. With none, the section is one "+ Add
  sub-task" row. The + and the row open the Quick add card set to this Task (`quickAdd.openSubtask`),
  which stays open for the next one; Esc or Back closes it.
-->
<script lang="ts">
  import { createQuery } from '@tanstack/svelte-query';
  import { onDestroy, tick, untrack } from 'svelte';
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
  import {
    drawnSubtasks,
    focusAfterClose,
    focusAfterRedraw,
    hideCompletedLabel,
    progressRing,
    subtaskHeader,
  } from './subtask-block';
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
  const drawn = $derived(drawnSubtasks(rows, hideCompleted));
  const header = $derived(subtaskHeader(done, rows.length));
  let section = $state<HTMLElement | null>(null);
  const RING_R = 6;
  const ring = $derived(progressRing(done, rows.length, RING_R));
  /** The Sub-task just added, whose row is outlined. */
  let flashId = $state<string | null>(null);
  let flashTimer: ReturnType<typeof setTimeout> | undefined;
  onDestroy(() => clearTimeout(flashTimer));

  function added(task: Task, where: string) {
    flashId = task.id;
    clearTimeout(flashTimer);
    flashTimer = setTimeout(() => (flashId = null), 1000);
    announceTaskAdded(task, where, (id) => taskSheet.open(id, 'modal'));
  }

  const rowHome = (id: string) =>
    section?.querySelector<HTMLElement>(`[data-task-row="${CSS.escape(id)}"] [data-row-home]`) ?? null;

  /** The composer closed: the focus goes to the Sub-task added last. False leaves it to the add row. */
  function focusAdded(lastAdded: string | null): boolean {
    const id = focusAfterClose(lastAdded, drawnIds());
    if (id === null) return false;
    void tick().then(() => {
      rowHome(id)?.focus({ preventScroll: true });
      rowHome(id)?.scrollIntoView({ block: 'nearest' });
    });
    return true;
  }

  const drawnIds = () => [...drawn.open, ...drawn.closed].map((t) => t.id);

  // Ticking a row moves it across the add row, which makes a new row of it and drops its focus,
  // whether a click, Space or Sync ticked it. Read before the redraw what has focus, then follow it.
  $effect.pre(() => {
    void drawn;
    untrack(() => {
      const row = document.activeElement?.closest<HTMLElement>('[data-task-row]');
      const id = row?.dataset.taskRow;
      if (!id || !row || !section?.contains(row)) return;
      const before = [...section.querySelectorAll<HTMLElement>('[data-task-row]')].map(
        (el) => el.dataset.taskRow ?? '',
      );
      void tick().then(() => {
        if (section?.contains(document.activeElement)) return;
        const to = focusAfterRedraw(id, before, drawnIds());
        if (to !== null) rowHome(to)?.focus({ preventScroll: true });
      });
    });
  });
</script>

{#snippet subRow(t: Task)}
  <div class="subtask-row border-b border-hairline {flashId === t.id ? 'flash-todo' : ''}">
    <TaskRow task={t} ontick={tickTask} onuntick={untickTask} draggable dateView inline nested via="modal" />
  </div>
{/snippet}

{#if !phone}
  {#if !kids.isPending}
    <section bind:this={section} aria-label="Sub-tasks" class="flex flex-col">
      {#if rows.length > 0}
        <div class="flex min-h-8 items-center gap-2 border-b border-hairline">
          <button
            type="button"
            aria-expanded={!folded}
            onclick={() => (folded = !folded)}
            class="-ml-5.5 flex min-h-8 cursor-pointer items-center gap-1 rounded-sm pr-1 pl-0.5 text-[0.8125rem] font-bold text-ink"
          >
            {#if folded}<ChevronRight class="size-4 text-muted" />{:else}<ChevronDown class="size-4 text-muted" />{/if}
            <span class="font-content">Sub-tasks</span>
          </button>
          <span class="inline-flex items-center gap-1.5 text-[0.8125rem] text-muted tabular-nums" aria-label="{done} of {rows.length} done">
            {#if header.progress}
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
            {/if}
            {header.count}
          </span>
          <span class="flex-1"></span>
          {#if header.progress}
            <button
              type="button"
              onclick={() => subtaskPrefs.set(parent.id, !hideCompleted)}
              class="min-h-8 cursor-pointer rounded-sm px-1.5 text-xs font-bold text-muted transition-colors duration-(--dur) ease-out hover:text-ink"
            >
              {hideCompletedLabel(hideCompleted)}
            </button>
          {/if}
        </div>
      {/if}
      {#if !folded}
        <div data-subtask-rows class="flex flex-col [&_.cursor-grab]:-left-5!">
          <!-- A group of its own for the drag: the open rows reorder among themselves, and nothing behind the modal takes the drop. -->
          <div data-task-group data-adopt="[]" data-indent="off" class="flex flex-col">
            {#each drawn.open as t (t.id)}
              {@render subRow(t)}
            {/each}
            <div data-group-end>
              <NewTaskRow
                label="Add sub-task"
                parentId={parent.id}
                listId={parent.list_id}
                hasTasks={rows.length > 0}
                onadded={added}
                onescape={focusAdded}
              />
            </div>
          </div>
          {#each drawn.closed as t (t.id)}
            {@render subRow(t)}
          {/each}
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
