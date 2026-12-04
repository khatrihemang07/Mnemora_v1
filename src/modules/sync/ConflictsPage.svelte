<!-- ConflictsPage: "Needs you", the texts two devices rewrote the same way, grouped by day, and below it "Resolved automatically", what Sync decided without asking. Leaving the page marks the log as visited. -->
<script lang="ts">
  import { createQuery, useQueryClient } from '@tanstack/svelte-query';
  import GitMerge from '~icons/lucide/git-merge';
  import NotebookPen from '~icons/lucide/notebook-pen';
  import FilePen from '~icons/lucide/file-pen';
  import { commands } from '../../lib/ipc/bindings';
  import { clock } from '../../lib/time/clock.svelte';
  import { dayLabel } from '../../lib/time/day-heading';
  import { readCore } from '../../lib/settings/core';
  import { settingsQuery } from '../../lib/settings/queries';
  import Button from '../../lib/ui/Button.svelte';
  import DayHeading from '../../lib/ui/DayHeading.svelte';
  import EmptyLine from '../../lib/ui/EmptyLine.svelte';
  import EmptyState from '../../lib/ui/EmptyState.svelte';
  import ErrorBanner from '../../lib/ui/ErrorBanner.svelte';
  import GroupLabel from '../../lib/ui/GroupLabel.svelte';
  import ListRow from '../../lib/ui/ListRow.svelte';
  import Skeleton from '../../lib/ui/Skeleton.svelte';
  import { moduleContext } from '../../shell/module-context';
  import { groupByDay, rowTitle, sidesText } from './conflicts';
  import { localDate } from './sync-log';
  import { conflictsQuery, watchConflicts } from './queries';
  import ResolvedList from './ResolvedList.svelte';
  import SyncFrame from './SyncFrame.svelte';

  const conflicts = createQuery(() => conflictsQuery);
  const rows = $derived(conflicts.data?.needs_you ?? []);
  const groups = $derived(groupByDay(rows));
  const resolved = $derived(conflicts.data?.resolved ?? []);
  const settings = createQuery(() => settingsQuery);
  const timeFormat = $derived(readCore(settings.data?.values).timeFormat);
  const client = useQueryClient();
  const today = $derived(localDate(clock.now));
  $effect(() => clock.subscribe());

  // The log counts as seen once the person has left it: the dots stay while they read.
  $effect(
    () => () =>
      void commands
        .syncResolutionsVisited()
        .then(() => client.invalidateQueries({ queryKey: ['sync', 'conflicts'] })),
  );

  $effect(() => {
    let stop: (() => void) | undefined;
    let gone = false;
    void watchConflicts().then((off) => (gone ? off() : (stop = off)));
    return () => {
      gone = true;
      stop?.();
    };
  });
</script>

<SyncFrame tab="conflicts">
  {#if conflicts.isError}
    <ErrorBanner error={conflicts.error} onretry={() => conflicts.refetch()} />
  {:else if conflicts.isPending}
    <Skeleton class="h-32 w-full" />
  {:else}
    {#if rows.length === 0 && resolved.length === 0}
      <EmptyState
        icon={GitMerge}
        hue="--hue-sync"
        title="Nothing needs you"
        description="If the same text is rewritten on two devices, both versions wait here for you to choose."
      />
    {:else if rows.length === 0}
      <EmptyLine data-needs-you>
        Nothing needs you. If the same text is rewritten on two devices, both versions wait here for you to choose.
      </EmptyLine>
    {:else}
      <GroupLabel class="pt-2" data-needs-you>Needs you · {rows.length}</GroupLabel>
      {#each groups as group (group.key)}
        <section aria-label={dayLabel(group.key, today)}>
          <DayHeading date={group.key} {today} sticky />
          <ul>
            {#each group.rows as row (row.id)}
              {@const Icon = row.module === 'journal' ? NotebookPen : FilePen}
              <ListRow
                as="li"
                class="grid grid-cols-[2rem_1fr_auto] items-center gap-x-3 gap-y-0.5 phone:grid-cols-[2rem_1fr]"
                data-conflict={row.id}
              >
                <span
                  class="row-span-2 grid size-8 place-items-center rounded-sm {row.module === 'journal'
                    ? 'bg-[color-mix(in_oklch,var(--hue-journal)_16%,transparent)] text-hue-journal'
                    : 'bg-[color-mix(in_oklch,var(--hue-todo)_16%,transparent)] text-hue-todo'}"
                >
                  <Icon class="size-4" />
                </span>
                <span class="min-w-0 truncate font-content font-medium">{rowTitle(row.subject, timeFormat)}</span>
                <span class="row-span-2 phone:col-start-2 phone:row-span-1 phone:row-start-3 phone:mt-1 phone:justify-self-start">
                  <Button size="sm" onclick={() => moduleContext.navigate(`/sync/conflicts/${row.id}`)}>
                    Compare
                  </Button>
                </span>
                <span class="col-start-2 font-content text-sm text-muted phone:row-start-2">{sidesText(row, timeFormat)}</span>
              </ListRow>
            {/each}
          </ul>
        </section>
      {/each}
    {/if}
    {#if resolved.length > 0}
      <ResolvedList rows={resolved} {timeFormat} {today} />
    {/if}
  {/if}
</SyncFrame>
