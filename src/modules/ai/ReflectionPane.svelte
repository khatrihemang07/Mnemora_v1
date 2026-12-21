<!--
  ReflectionPane: one period's page on the Reflections page: the status line (off, or the Backlog's
  waiting and failure lines), a Week's Days or a Month's Weeks (or a Day's link to its Week) and the
  Reflection itself. The page draws one for the current period and, while a swipe moves it, one for
  the neighbouring period beside it (`live` is false there: it hands the page's ⋯ menu nothing). It
  asks its own questions (the period's records, the status), which the page's own share a cache with.
-->
<script lang="ts">
  import { createQuery } from '@tanstack/svelte-query';
  import ChevronRight from '~icons/lucide/chevron-right';
  import type { ReflectionKind } from '../../lib/ipc/bindings';
  import { clock } from '../../lib/time/clock.svelte';
  import type { MenuItem } from '../../lib/ui/Menu.svelte';
  import TextLink from '../../lib/ui/TextLink.svelte';
  import { moduleContext } from '../../shell/module-context';
  import { reflectionsSettingsPath } from './links';
  import { tryReflectionsNow } from './next-actions';
  import { datesOptions, reflectionStatusOptions } from './queries';
  import { periodMark, viewSpan } from './reflection-marks';
  import ReflectionParts, { type Part } from './ReflectionParts.svelte';
  import { daysOfWeek, periodLabel, periodStartOf, weekdayOf, weekOfLabel, weeksOfMonth } from './reflection-period';
  import { reflectionsBar } from './reflection-text';
  import { useLocalContext } from './reflections-local.svelte';
  import ReflectionView from './ReflectionView.svelte';

  interface Props {
    kind: ReflectionKind;
    start: string;
    /** The current period's page; false for a neighbour only being looked at. */
    live: boolean;
    /** Opens a period (a Day of the Week, a Week of the Month, the Week of a Day). */
    onopen: (kind: ReflectionKind, start: string) => void;
    onask: (text: string) => void;
    /** The rows of the page's ⋯ menu, set by the live pane only. */
    items?: MenuItem[];
  }
  let { kind, start, live, onopen, onask, items = $bindable([]) }: Props = $props();

  /** A phone's 44px hit area around a line of text, with no change to the layout. */
  const HIT = 'phone:-my-3 phone:inline-block phone:px-2 phone:-mx-2 phone:py-3';

  const local = useLocalContext();
  const status = createQuery(() => reflectionStatusOptions);
  const now = $derived({
    today: local.today,
    hour: clock.now.getHours(),
    weekStart: local.weekStart,
  });
  const span = $derived(viewSpan(kind, start));
  const dates = createQuery(() => datesOptions(span[0], span[1], local.context()));
  const hasRecords = $derived(dates.data ? periodMark(kind, start, dates.data) !== 'quiet' : null);
  const bar = $derived(reflectionsBar(status.data ?? null));
  const off = $derived(status.data?.enabled === false);

  const parts = $derived.by((): Part[] => {
    if (kind === 'week') {
      return daysOfWeek(start).map((day) => ({
        kind: 'day',
        start: day,
        top: weekdayOf(day),
        bottom: String(Number(day.slice(8))),
        mark: dates.data ? periodMark('day', day, dates.data, now) : null,
      }));
    }
    if (kind === 'month') {
      return weeksOfMonth(start, local.weekStart).map((week) => ({
        kind: 'week',
        start: week,
        top: 'Week',
        bottom: periodLabel('week', week),
        mark: dates.data ? periodMark('week', week, dates.data, now) : null,
      }));
    }
    return [];
  });
  const partsLabel = $derived(kind === 'week' ? 'Days of this Week' : 'Weeks of this Month');

  let viewItems = $state<MenuItem[]>([]);
  $effect(() => {
    if (live) items = viewItems;
  });
</script>

<div class="mx-auto flex w-full max-w-(--page-width) flex-col gap-4">
  {#if off}
    <p class="text-center text-sm text-muted" role="status">
      Reflections are off.
      <TextLink
        class="font-semibold underline underline-offset-2"
        onclick={() => moduleContext.navigate(reflectionsSettingsPath)}>Turn them on in AI Settings</TextLink
      >
    </p>
  {:else if bar && bar.kind !== 'making'}
    <p class="text-center text-sm text-muted" role="status">
      {bar.text}
      {#if bar.kind === 'waiting'}
        ·
        <TextLink
          class="font-semibold underline underline-offset-2 {HIT}"
          onclick={() => void tryReflectionsNow(local.context())}>Try now</TextLink
        >
      {/if}
    </p>
  {/if}
  {#if parts.length > 0}
    <ReflectionParts {parts} label={partsLabel} onopen={onopen} />
  {:else if kind === 'day'}
    <div class="flex justify-center">
      <TextLink
        class="inline-flex items-center gap-0.5 text-sm text-muted phone:-my-3 phone:py-3"
        onclick={() => onopen('week', periodStartOf('week', start, local.weekStart))}
      >
        {weekOfLabel(periodStartOf('week', start, local.weekStart))}
        <ChevronRight class="size-3.5" aria-hidden="true" />
      </TextLink>
    </div>
  {/if}
  <ReflectionView {kind} {start} {hasRecords} {onask} bind:items={viewItems} />
</div>
