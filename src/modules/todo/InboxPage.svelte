<!--
  InboxPage: open Tasks that belong to no List, each with its diamond; "+ New task" at the end adds
  inline. On Mac and web completed Tasks stay right after it, greyed (`ListDoneSection`,
  `todo_inbox_done`), before the "No date, in a List" group.
  "Group:" (None, Priority, Due date) and "Sort:" (Manual, Due date, Priority, Title,
  Recently added) are remembered; grouping happens first and the sort orders each group, and
  dragging is off while sorted. Under them a separate "No date, in a List" group shows undated Tasks
  that already sit in a List: they are not part of the Inbox's count. Ticking removes the Task at
  once and offers Undo.
-->
<script lang="ts">
  import { createQuery, keepPreviousData } from '@tanstack/svelte-query';
  import { countLabel } from '../../lib/count-label';
  import type { TaskGroup, TaskSort } from '../../lib/ipc/bindings';
  import { viewport } from '../../lib/viewport.svelte';
  import EmptyLine from '../../lib/ui/EmptyLine.svelte';
  import ErrorBanner from '../../lib/ui/ErrorBanner.svelte';
  import PageHeader from '../../lib/ui/PageHeader.svelte';
  import PageTitle from '../../lib/ui/PageTitle.svelte';
  import Skeleton from '../../lib/ui/Skeleton.svelte';
  import { canDrag, GROUP_OPTIONS, GROUP_PREF_KEYS, INBOX_SORT_PREF } from './arrange';
  import { todoClock } from './clock.svelte';
  import { COMPLETED_PAGE } from './completed';
  import ListDoneSection from './ListDoneSection.svelte';
  import { todoNav } from './nav.svelte';
  import TodoActions from './TodoActions.svelte';
  import { inboxDoneQuery, inboxQuery, savePreference } from './queries';
  import { useSidebar } from './sidebar.svelte';
  import TaskGroups from './TaskGroups.svelte';
  import { openCount } from './today-header';
  import ViewOptions from './ViewOptions.svelte';
  import { VIEW_ICONS } from './view-icons';

  const inbox = createQuery(() => inboxQuery(todoClock.today));
  const sidebar = useSidebar();
  const view = $derived(inbox.data);
  // Tasks with no List, and the "No date, in a List" group that is not part of the Inbox. The
  // completed Tasks come between the two, right after "+ Add task"; a phone draws all groups in one.
  const own = $derived(
    view?.groups.filter((g) => viewport.isPhone || g.key.kind !== 'no_date_in_list') ?? [],
  );
  const inLists = $derived(
    view?.groups.filter((g) => !viewport.isPhone && g.key.kind === 'no_date_in_list') ?? [],
  );
  /** What the Inbox badge counts and what "Inbox zero" is about. */
  const loose = $derived(openCount(own.filter((g) => g.key.kind !== 'no_date_in_list')));
  // Mac and web keep completed Tasks under the list, a page at a time.
  let doneLimit = $state(COMPLETED_PAGE);
  const done = createQuery(() => ({
    ...inboxDoneQuery(todoClock.today, doneLimit),
    enabled: !viewport.isPhone,
    placeholderData: keepPreviousData,
  }));
  /** The big title has scrolled out: the top bar's small one fades in. */
  let titleOut = $state(false);
</script>

{#snippet groups(list: TaskGroup[], sort: TaskSort)}
  <TaskGroups
    groups={list}
    today={todoClock.today}
    lists={sidebar.lists}
    showList
    arrangeable={canDrag(sort)}
  />
{/snippet}

<PageHeader title="Inbox" icon={VIEW_ICONS.inbox} hue="--hue-todo" moduleActions back={todoNav.backControl} {titleOut}>
  {#snippet actions()}<TodoActions />{/snippet}
  {#snippet subline()}{#if view}{countLabel(loose, 'task')}{/if}{/snippet}
</PageHeader>
<div class="page-column">
  <PageTitle title="Inbox" icon={VIEW_ICONS.inbox} bind:out={titleOut} />
  {#if inbox.isPending}
    <div class="flex flex-col gap-3 py-2">
      <Skeleton class="h-5 w-64" />
      <Skeleton class="h-5 w-48" />
    </div>
  {:else if inbox.isError}
    <ErrorBanner message="The Inbox couldn't load." error={inbox.error} onretry={() => inbox.refetch()} />
  {:else if view}
    <ViewOptions
      class="mb-1 justify-end"
      groupBy={view.group_by}
      groupOptions={GROUP_OPTIONS.inbox}
      ongroup={(next) => void savePreference(GROUP_PREF_KEYS.inbox, next)}
      sort={view.sort}
      onsort={(next) => void savePreference(INBOX_SORT_PREF, next)}
    />
    {@render groups(own, view.sort)}
    {#if loose === 0}
      <EmptyLine>
        <b class="font-semibold text-muted">Inbox zero.</b> New Tasks without a List land here.
      </EmptyLine>
    {/if}
    {#if !viewport.isPhone && done.data}
      <ListDoneSection
        done={done.data.done}
        moreShown={done.data.more_shown}
        moreFolded={done.data.more_folded}
        onmore={() => (doneLimit += COMPLETED_PAGE)}
      />
    {/if}
    {@render groups(inLists, view.sort)}
  {/if}
</div>
