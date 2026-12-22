<!--
  TaskGroups: a view's groups, as Rust made them. Each group has its heading (Overdue in red, a
  Priority with its flag, a day in the serif display, a List that opens it, "No date, in a List"),
  its Tasks and, at the end, "+ New task" starting from the group (its day and List; never its
  Priority). The sections carry the markers the drag controller reads (drag.svelte.ts): a group
  that is sorted cannot be dropped into, and its rows are not reordered by ⌥↑/⌥↓.
-->
<script lang="ts">
  import type { Snippet } from 'svelte';
  import { countLabel } from '../../lib/count-label';
  import type { TaskGroup, TodoList } from '../../lib/ipc/bindings';
  import { dayLine } from './today-header';
  import DayHeading from '../../lib/ui/DayHeading.svelte';
  import { dayLabel } from '../../lib/time/day-heading';
  import { addDefaults, groupHeading, groupTakesTasks } from './arrange';
  import GroupLabel from '../../lib/ui/GroupLabel.svelte';
  import GroupHeader from './GroupHeader.svelte';
  import ListGlyph from './ListGlyph.svelte';
  import { todoNav } from './nav.svelte';
  import NewTaskRow from './NewTaskRow.svelte';
  import { tickTask, untickTask } from './task-actions';
  import { visibleRows } from './tree';
  import TaskRow from './TaskRow.svelte';
  import { viewport } from '../../lib/viewport.svelte';
  import { VIEW_ICONS } from './view-icons';
  import { listView, smartView } from './views';

  interface Props {
    groups: readonly TaskGroup[];
    today: string;
    lists: ReadonlyMap<string, TodoList>;
    /** Rows can be reordered by dragging (the manual order is in force). */
    arrangeable?: boolean;
    /** Rows show their List at the right (views that mix Lists; List groups already say it). */
    showList?: boolean;
    /** Today's own group is headed "Today" (under an Overdue group). */
    showToday?: boolean;
    /** Desktop Today: today's group is headed with this written day ("21 Dec · Today · Monday"). */
    todayLabel?: string;
    /** Today and Upcoming on desktop: a parent's count toggles its Sub-tasks inline (see TaskRow). */
    dateView?: boolean;
    /** Rows leave their date out where the group already says it. */
    hideDate?: (group: TaskGroup) => boolean;
    /** The words of "+ New task" at the end of a group. */
    addLabel?: (group: TaskGroup) => string;
    /** The Overdue group's actions, at the right of its heading ("Reschedule"). */
    overdueActions?: Snippet;
    /** Today's day group gets a day heading with its Today badge (Upcoming starts with today). */
    todayAsDay?: boolean;
    /** A day without Tasks shows its heading dimmed and without a count. */
    dimEmpty?: boolean;
    /** Whether a group shows its "+ New task" row (default: all). */
    addShown?: (group: TaskGroup) => boolean;
    /**
     * The rows are a Sub-task tree (the Inbox, a List, All): dragging sideways indents. Today and
     * Upcoming list Sub-tasks flat, with their parent named, and do not take that drag.
     */
    nested?: boolean;
  }
  let {
    groups,
    today,
    lists,
    arrangeable = true,
    showList = false,
    showToday = false,
    todayLabel,
    dateView = false,
    hideDate = () => false,
    addLabel = () => 'New task',
    overdueActions,
    todayAsDay = false,
    dimEmpty = false,
    addShown = () => true,
    nested = true,
  }: Props = $props();

  const InboxIcon = VIEW_ICONS.inbox;
  // Today and Upcoming on desktop: the heading stays under the top bar (under Upcoming's week strip)
  // while its rows scroll, and a row brought into view keeps clear of it.
  const pinned = $derived(dateView ? 'sticky top-(--pin-top,-0.75rem) z-[5] bg-bg' : '');
  const listOf = (id: string | null) => (id ? (lists.get(id) ?? null) : null);
  const idOf = (group: TaskGroup) => JSON.stringify(group.key);
  const dateOf = (group: TaskGroup) => (group.key.kind === 'day' ? group.key.date : null);
</script>

{#each groups as group (idOf(group))}
  {@const heading = groupHeading(group.key, { today, lists, showToday, todayAsDay, todayLabel })}
  {@const day = dateOf(group)}
  <section
    id={day ? `upcoming-${day}` : undefined}
    aria-label={heading.kind === 'label'
      ? heading.label
      : heading.kind === 'day'
        ? dayLabel(heading.date, today)
        : heading.kind === 'list'
          ? (heading.list?.name ?? 'Inbox')
          : 'Tasks'}
    data-task-group
    data-adopt={JSON.stringify(group.adopt)}
    data-drag={arrangeable ? undefined : 'off'}
    data-indent={nested ? undefined : 'off'}
    class="scroll-mt-[var(--group-top,5rem)] {dateView
      ? '[&_[data-task-row]]:scroll-mt-[calc(var(--group-top,0px)+3rem)]'
      : ''}"
  >
    {#if heading.kind === 'label'}
      <GroupHeader
        label={heading.label}
        count={group.tasks.length}
        tone={heading.tone}
        priority={heading.priority}
        icon={heading.icon}
        sentence={heading.sentence}
        actions={group.key.kind === 'overdue' ? overdueActions : undefined}
        class={pinned}
      />
    {:else if heading.kind === 'day' && !viewport.isPhone}
      <GroupLabel underlined data-day-heading={heading.date} class={pinned}>
        <!-- An empty day dims its words only: the pinned heading itself stays opaque over the rows. -->
        <h2 class="inline {dimEmpty && group.tasks.length === 0 ? 'opacity-45' : ''}">{dayLine(heading.date, today)}</h2>
      </GroupLabel>
    {:else if heading.kind === 'day'}
      <DayHeading
        date={heading.date}
        {today}
        summary={dimEmpty && group.tasks.length === 0 ? undefined : countLabel(group.tasks.length, 'task')}
        class={dimEmpty && group.tasks.length === 0 ? 'opacity-45' : ''}
      />
    {:else if heading.kind === 'list'}
      <GroupLabel underlined={!viewport.isPhone} class={pinned}>
        <button
          type="button"
          onclick={() => todoNav.go(heading.list ? listView(heading.list.id) : smartView('inbox'))}
          class="flex cursor-pointer items-center gap-1.5 rounded-sm tracking-[inherit] phone:uppercase transition-colors duration-(--dur) ease-out hover:text-ink"
        >
          {#if heading.list}
            <ListGlyph emoji={heading.list.emoji} />
            {heading.list.name}
          {:else}
            <InboxIcon class="size-3" />
            Inbox
          {/if}
          <span class="font-medium tabular-nums phone:inline desktop:hidden">{group.tasks.length}</span>
        </button>
      </GroupLabel>
    {/if}

    {#each visibleRows(group.tasks) as task (task.id)}
      <TaskRow
        {task}
        ontick={tickTask}
        onuntick={untickTask}
        draggable={arrangeable}
        hideDate={hideDate(group)}
        {dateView}
        list={showList && group.key.kind !== 'list' ? listOf(task.list_id) : null}
        listed={dateView && showList && group.key.kind !== 'list'}
      />
    {/each}
    <div data-group-end>
      {#if groupTakesTasks(group) && addShown(group)}
        {@const defaults = addDefaults(group.adopt)}
        <NewTaskRow
          date={defaults.date}
          listId={defaults.listId ?? null}
          label={addLabel(group)}
          hasTasks={group.tasks.length > 0}
        />
      {/if}
    </div>
  </section>
{/each}
