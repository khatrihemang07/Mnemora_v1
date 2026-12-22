<!--
  InboxPage: open Tasks that belong to no List, each with its diamond; "+ New task" at the end adds
  inline. On Mac and web completed Tasks stay after it, greyed (`ListDoneSection`, `inboxDone`).
  "Group:" (None, Priority, Due date) and "Sort:" (Manual, Due date, Priority, Title,
  Recently added) are remembered; grouping happens first and the sort orders each group, and
  dragging is off while sorted. Under them a separate "No date, in a List" group shows undated Tasks
  that already sit in a List: they are not part of the Inbox's count. Ticking removes the Task at
  once and offers Undo.
-->
<script lang="ts">
  import { createInfiniteQuery, createQuery } from '@tanstack/svelte-query';
  import { countLabel } from '../../lib/count-label';
  import { settingsQuery } from '../../lib/settings/queries';
  import { viewport } from '../../lib/viewport.svelte';
  import EmptyLine from '../../lib/ui/EmptyLine.svelte';
  import ErrorBanner from '../../lib/ui/ErrorBanner.svelte';
  import PageHeader from '../../lib/ui/PageHeader.svelte';
  import PageTitle from '../../lib/ui/PageTitle.svelte';
  import Skeleton from '../../lib/ui/Skeleton.svelte';
  import { canDrag, GROUP_OPTIONS, GROUP_PREF_KEYS, INBOX_SORT_PREF } from './arrange';
  import { todoClock } from './clock.svelte';
  import { inboxDone } from './completed';
  import ListDoneSection from './ListDoneSection.svelte';
  import { todoNav } from './nav.svelte';
  import TodoActions from './TodoActions.svelte';
  import { doneQuery, inboxQuery, savePreference } from './queries';
  import { readTodo } from './settings';
  import { useSidebar } from './sidebar.svelte';
  import TaskGroups from './TaskGroups.svelte';
  import ViewOptions from './ViewOptions.svelte';
  import { VIEW_ICONS } from './view-icons';

  const inbox = createQuery(() => inboxQuery(todoClock.today));
  const sidebar = useSidebar();
  const view = $derived(inbox.data);
  /** Tasks with no List: what the Inbox badge counts and what "Inbox zero" is about. */
  const loose = $derived(
    view?.groups
      .filter((g) => g.key.kind !== 'no_date_in_list')
      .reduce((n, g) => n + g.tasks.length, 0) ?? 0,
  );
  // Mac and web keep completed Tasks under the list, read from the Done view's days.
  const settings = createQuery(() => settingsQuery);
  const doneMode = $derived(readTodo(settings.data?.values).doneInLists);
  const done = createInfiniteQuery(() => ({
    ...doneQuery(todoClock.today),
    enabled: !viewport.isPhone && doneMode !== 'hidden',
  }));
  const completed = $derived(
    inboxDone(
      done.data?.pages.flatMap((p) => p.days) ?? [],
      todoClock.today,
      new Set(view?.groups.flatMap((g) => g.tasks.map((t) => t.id))),
      doneMode,
    ),
  );
  /** The big title has scrolled out: the top bar's small one fades in. */
  let titleOut = $state(false);
</script>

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
    <TaskGroups
      groups={view.groups}
      today={todoClock.today}
      lists={sidebar.lists}
      showList
      arrangeable={canDrag(view.sort)}
    />
    {#if loose === 0}
      <EmptyLine>
        <b class="font-semibold text-muted">Inbox zero.</b> New Tasks without a List land here.
      </EmptyLine>
    {/if}
    {#if !viewport.isPhone}
      <ListDoneSection
        done={completed}
        hasMore={done.hasNextPage && doneMode !== 'hidden'}
        onmore={() => void done.fetchNextPage()}
      />
    {/if}
  {/if}
</div>
