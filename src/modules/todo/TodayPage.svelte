<!--
  TodayPage: what is due today. On a phone it is headed with the full date, a thin progress bar and
  "N of M done".
  With nothing due and nothing Overdue it shows the EmptyState (cup and vase drawing, "What do you need to get done today?"). A red Overdue group sits on top with a red "Reschedule" link; then today's
  Tasks (timed ones first, by time, then the rest in manual order), grouped by Priority, by List or
  not at all ("Group:" at the right, remembered); a Task due today whose time has passed stays here
  with its time in red. Tasks done today sit struck through under "Completed today"; on Mac and web
  there is no progress bar and no such heading: they follow "+ Add task", greyed, and the group
  headings stay under the top bar while their rows scroll. "+ New task"
  adds a Task due today (P4 unless typed, even inside a Priority group). Midnight rolls the page
  over by itself: the query is keyed by the day.
-->
<script lang="ts">
  import { createQuery } from '@tanstack/svelte-query';
  import DayHeading from '../../lib/ui/DayHeading.svelte';
  import EmptyLine from '../../lib/ui/EmptyLine.svelte';
  import EmptyState from '../../lib/ui/EmptyState.svelte';
  import ErrorBanner from '../../lib/ui/ErrorBanner.svelte';
  import Kbd from '../../lib/ui/Kbd.svelte';
  import CircleCheck from '~icons/lucide/circle-check';
  import { countLabel } from '../../lib/count-label';
  import PageHeader from '../../lib/ui/PageHeader.svelte';
  import PageTitle from '../../lib/ui/PageTitle.svelte';
  import { viewport } from '../../lib/viewport.svelte';
  import TodayEmptyArt from './TodayEmptyArt.svelte';
  import TodoActions from './TodoActions.svelte';
  import Skeleton from '../../lib/ui/Skeleton.svelte';
  import { todoClock } from './clock.svelte';
  import { GROUP_PREF_KEYS, groupTakesTasks, todayGroupOptions } from './arrange';
  import GroupHeader from './GroupHeader.svelte';
  import ListDoneSection from './ListDoneSection.svelte';
  import NewTaskRow from './NewTaskRow.svelte';
  import { countsQuery, savePreference, todayQuery } from './queries';
  import { useSidebar } from './sidebar.svelte';
  import { tickTask, untickTask } from './task-actions';
  import TaskGroups from './TaskGroups.svelte';
  import TaskRow from './TaskRow.svelte';
  import ViewOptions from './ViewOptions.svelte';
  import { VIEW_ICONS } from './view-icons';
  import RescheduleLink from './RescheduleLink.svelte';
  import { openCount, progressPercent, todayHeading } from './today-header';

  const today = createQuery(() => todayQuery(todoClock.today));
  // Whether any Task exists at all: with none, the empty page hints at how to start.
  const counts = createQuery(() => countsQuery());
  const firstRun = $derived(counts.data?.any_tasks === false);
  const sidebar = useSidebar();
  const lists = $derived(sidebar.lists);

  const view = $derived(today.data);
  const overdue = $derived(view?.groups.find((g) => g.key.kind === 'overdue') ?? null);
  /** Nothing is due today: no group of today's Tasks has a Task, or none is left to add into. */
  const dueToday = $derived(
    view?.groups.filter((g) => g.key.kind !== 'overdue').reduce((n, g) => n + g.tasks.length, 0) ?? 0,
  );
  const done = $derived(view?.done.length ?? 0);
  const percent = $derived(progressPercent(done, view?.total ?? 0));
  const open = $derived(openCount(view?.groups ?? []));
  /** The big title has scrolled out: the top bar's small one fades in. */
  let titleOut = $state(false);

</script>

{#snippet progress()}
  {#if view && view.total > 0}
    <span class="flex items-center gap-2 text-muted">
      <span
        class="h-1.5 w-24 overflow-hidden rounded-full bg-line"
        role="progressbar"
        aria-label="Done today"
        aria-valuemin={0}
        aria-valuemax={view.total}
        aria-valuenow={done}
      >
        <span class="block h-full rounded-full bg-hue-todo transition-[width] duration-(--dur) ease-out" style="width: {percent}%"></span>
      </span>
      <span>{done} of {view.total} done</span>
    </span>
  {/if}
{/snippet}
{#snippet options()}
  {#if view}
    <ViewOptions
      groupBy={view.group_by}
      groupOptions={todayGroupOptions(viewport.isPhone)}
      ongroup={(next) => void savePreference(GROUP_PREF_KEYS.today, next)}
    />
  {/if}
{/snippet}

<PageHeader title="Today" icon={VIEW_ICONS.today} hue="--hue-todo" moduleActions {titleOut}>
  {#snippet actions()}<TodoActions />{/snippet}
  {#snippet subline()}{#if view}{countLabel(open, 'task')}{/if}{/snippet}
</PageHeader>
<div class="page-column">
  <PageTitle title="Today" icon={VIEW_ICONS.today} bind:out={titleOut}>
    {#snippet sub()}
      {#if view}<span class="inline-flex items-center gap-1.5"><CircleCheck class="size-3.5" />{countLabel(open, 'task')}</span>{/if}
    {/snippet}
    {#snippet aside()}{@render options()}{/snippet}
  </PageTitle>
  {#if today.isPending}
    <div class="flex flex-col gap-3 py-2">
      <Skeleton class="h-5 w-64" />
      <Skeleton class="h-5 w-48" />
    </div>
  {:else if today.isError}
    <ErrorBanner message="Today couldn't load." error={today.error} onretry={() => today.refetch()} />
  {:else if view}
    {#if viewport.isPhone}
      <DayHeading date={todoClock.today} today={todoClock.today}>
        {#snippet summary()}{@render progress()}{/snippet}
        {#snippet actions()}{@render options()}{/snippet}
      </DayHeading>
    {/if}

    <TaskGroups
      nested={false}
      groups={view.groups}
      today={todoClock.today}
      {lists}
      showList
      showToday={overdue !== null}
      todayLabel={viewport.isPhone ? undefined : todayHeading(todoClock.today)}
      dateView={!viewport.isPhone}
      hideDate={(g) => g.key.kind !== 'overdue'}
    >
      {#snippet overdueActions()}
        <RescheduleLink tasks={overdue?.tasks ?? []} />
      {/snippet}
    </TaskGroups>
    {#if !view.groups.some(groupTakesTasks)}
      <!-- Only Overdue Tasks listed still makes this the row under a list. -->
      <NewTaskRow date={todoClock.today} hasTasks={open > 0} />
    {/if}
    {#if dueToday === 0 && overdue === null}
      <EmptyState
        title="What do you need to get done today?"
        description={done > 0
          ? `You finished ${done} ${done === 1 ? 'task' : 'tasks'} today.`
          : 'By default, tasks added here will be scheduled for today.'}
      >
        {#snippet illustration()}<TodayEmptyArt />{/snippet}
      </EmptyState>
      {#if firstRun}
        <EmptyLine data-first-run>
          Try: <span class="text-muted">Call mum tomorrow 6pm p2</span>. Press <Kbd keys="Q" /> to add a Task from anywhere.
        </EmptyLine>
      {/if}
    {/if}

    {#if !viewport.isPhone}
      <ListDoneSection done={{ mode: 'shown', shown: view.done, folded: [] }} {lists} />
    {:else if view.done.length > 0}
      <section aria-label="Completed today">
        <GroupHeader label="Completed today" count={view.done.length} />
        {#each view.done as task (task.id)}
          <TaskRow {task} ontick={tickTask} onuntick={untickTask} list={task.list_id ? (lists.get(task.list_id) ?? null) : null} />
        {/each}
      </section>
    {/if}
  {/if}
</div>

