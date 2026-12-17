<!--
  ReflectionsPage: /ai/reflections?kind=day|week|month&date=YYYY-MM-DD. One Reflection as a document
  with the kind control (Day · Week · Month), a pager row (‹ Tue 15 Dec › and a calendar button, both
  opening the picker), the Backlog's line, a strip of the period's parts (a Week's Days, a Month's
  Weeks) or the link to a Day's Week, and the Reflection itself. Kind and date live in the URL; every
  move replaces the history entry, so Back leaves the page and does not walk through dates.
  Keys: ←/→ step, D/W/M switch kind, . the current period, / the picker.
-->
<script lang="ts">
  import { createQuery } from '@tanstack/svelte-query';
  import BookOpen from '~icons/lucide/book-open';
  import ChevronRight from '~icons/lucide/chevron-right';
  import Ellipsis from '~icons/lucide/ellipsis';
  import type { ReflectionKind } from '../../lib/ipc/bindings';
  import { isTypingTarget, overlayOpenIn } from '../../lib/bare-key';
  import { usePageSlot } from '../../lib/router';
  import { clock } from '../../lib/time/clock.svelte';
  import IconButton from '../../lib/ui/IconButton.svelte';
  import type { MenuItem } from '../../lib/ui/Menu.svelte';
  import PageHeader from '../../lib/ui/PageHeader.svelte';
  import TextLink from '../../lib/ui/TextLink.svelte';
  import { viewport } from '../../lib/viewport.svelte';
  import { moduleContext } from '../../shell/module-context';
  import { router } from '../../shell/router';
  import ActionMenu from './ActionMenu.svelte';
  import { aiRequests } from './ai-requests.svelte';
  import { reflectionsSettingsPath } from './links';
  import { tryReflectionsNow } from './next-actions';
  import { datesOptions, reflectionStatusOptions } from './queries';
  import ReflectionBacklog from './ReflectionBacklog.svelte';
  import ReflectionKindBar from './ReflectionKindBar.svelte';
  import { reflectionKey } from './reflection-keys';
  import { periodMark, viewSpan } from './reflection-marks';
  import ReflectionPager from './ReflectionPager.svelte';
  import ReflectionParts, { type Part } from './ReflectionParts.svelte';
  import ReflectionPicker from './ReflectionPicker.svelte';
  import {
    canStepBack,
    canStepForward,
    daysOfWeek,
    KIND_LABEL,
    periodLabel,
    periodStartOf,
    resolveView,
    stepPeriod,
    weekdayOf,
    weekOfLabel,
    weeksOfMonth,
  } from './reflection-period';
  import { reflectionsBar } from './reflection-text';
  import { useLocalContext } from './reflections-local.svelte';
  import ReflectionView from './ReflectionView.svelte';

  const slot = usePageSlot();
  const local = useLocalContext();
  const status = createQuery(() => reflectionStatusOptions);

  const now = $derived({
    today: local.today,
    hour: clock.now.getHours(),
    weekStart: local.weekStart,
  });
  /** What the address asks for: a Day at the last finished Day when it says nothing. */
  const view = $derived(resolveView(slot.param('kind'), slot.param('date'), now));
  const kind = $derived(view.kind);
  const start = $derived(view.start);

  const span = $derived(viewSpan(kind, start));
  const dates = createQuery(() => datesOptions(span[0], span[1], local.context()));
  const earliest = $derived(dates.data?.earliest ?? null);
  const hasRecords = $derived(
    dates.data ? periodMark(kind, start, dates.data) !== 'quiet' : null,
  );

  const noun = $derived(KIND_LABEL[kind]);
  const label = $derived(periodLabel(kind, start));
  const canBack = $derived(canStepBack(kind, start, earliest));
  const canForward = $derived(canStepForward(kind, start, local.today, local.weekStart));
  const bar = $derived(reflectionsBar(status.data ?? null));
  const off = $derived(status.data?.enabled === false);

  const parts = $derived.by((): Part[] => {
    if (kind === 'week') {
      return daysOfWeek(start).map((day) => ({
        kind: 'day',
        start: day,
        top: weekdayOf(day),
        bottom: String(Number(day.slice(8))),
        mark: dates.data ? periodMark('day', day, dates.data) : null,
      }));
    }
    if (kind === 'month') {
      return weeksOfMonth(start, local.weekStart).map((week) => ({
        kind: 'week',
        start: week,
        top: 'Week',
        bottom: periodLabel('week', week),
        mark: dates.data ? periodMark('week', week, dates.data) : null,
      }));
    }
    return [];
  });
  const partsLabel = $derived(kind === 'week' ? 'Days of this Week' : 'Weeks of this Month');

  /** Goes to a period: kind and date together, replacing the entry so Back leaves the page. */
  function go(to: ReflectionKind, from: string) {
    void router.navigate(`/ai/reflections?kind=${to}&date=${from}`, { replace: true, instant: true });
  }

  const step = (direction: -1 | 1) => go(kind, stepPeriod(kind, start, direction));
  /** A new kind carries the date: the period of that kind holding this period's first day. */
  const switchKind = (to: ReflectionKind) => {
    if (to !== kind) go(to, periodStartOf(to, start, local.weekStart));
  };
  const toCurrent = () => go(kind, periodStartOf(kind, local.today, local.weekStart));

  let pickerOpen = $state(false);
  let pagerRef = $state<HTMLElement | null>(null);
  let menuOpen = $state(false);
  let menuButton = $state<HTMLButtonElement | null>(null);
  let items = $state<MenuItem[]>([]);

  function ask(text: string) {
    aiRequests.askAbout(text);
    moduleContext.navigate('/ai');
  }

  function onkeydown(e: KeyboardEvent) {
    if (!slot.active) return;
    const key = reflectionKey(e, { target: e.target, overlayOpen: overlayOpenIn(document) });
    if (key === null || isTypingTarget(e.target)) return;
    e.preventDefault();
    if (key === 'back') {
      if (canBack) step(-1);
    } else if (key === 'forward') {
      if (canForward) step(1);
    } else if (key === 'today') toCurrent();
    else if (key === 'picker') pickerOpen = true;
    else switchKind(key);
  }
</script>

<svelte:window {onkeydown} />

{#snippet menu()}
  {#if items.length > 0}
    <IconButton
      icon={Ellipsis}
      label="Reflection menu"
      variant="ghost"
      class="phone:size-11"
      bind:ref={menuButton}
      onclick={() => (menuOpen = true)}
    />
  {/if}
{/snippet}

<div class="flex h-full min-h-0 flex-col">
  {#if viewport.isPhone}
    <!-- The minimal phone header: a small centred title and the menu. -->
    <div class="grid shrink-0 grid-cols-[2.75rem_minmax(0,1fr)_2.75rem] items-center gap-2 px-(--pad) pt-(--pad) pb-2">
      <span aria-hidden="true"></span>
      <h1 class="min-w-0 truncate text-center text-sm font-medium text-ink">Reflections</h1>
      <span class="justify-self-end">{@render menu()}</span>
    </div>
  {:else}
    <div class="shrink-0 px-(--pad) pt-(--pad) empty:hidden">
      <PageHeader title="Reflections" icon={BookOpen} hue="--hue-ai">
        {#snippet actions()}{@render menu()}{/snippet}
      </PageHeader>
    </div>
  {/if}

  <div class="flex shrink-0 flex-col items-center gap-2 px-(--pad) pt-2 pb-2">
    <ReflectionKindBar {kind} onchange={switchKind} />
    <ReflectionPager
      {label}
      {noun}
      {canBack}
      {canForward}
      {pickerOpen}
      bind:ref={pagerRef}
      onstep={step}
      onpicker={() => (pickerOpen = true)}
    />
  </div>

  <div class="min-h-0 flex-1 overflow-y-auto px-(--pad) pt-2 pb-10">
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
              class="font-semibold underline underline-offset-2"
              onclick={() => void tryReflectionsNow(local.context())}>Try now</TextLink
            >
          {/if}
        </p>
      {/if}
      <ReflectionBacklog />
      {#if parts.length > 0}
        <ReflectionParts {parts} label={partsLabel} onopen={go} />
      {:else if kind === 'day'}
        <div class="flex justify-center">
          <TextLink
            class="inline-flex items-center gap-0.5 text-sm text-muted"
            onclick={() => go('week', periodStartOf('week', start, local.weekStart))}
          >
            {weekOfLabel(periodStartOf('week', start, local.weekStart))}
            <ChevronRight class="size-3.5" aria-hidden="true" />
          </TextLink>
        </div>
      {/if}
      {#key `${kind}:${start}`}
        <ReflectionView {kind} {start} {hasRecords} onask={ask} bind:items />
      {/key}
    </div>
  </div>
</div>

<ReflectionPicker bind:open={pickerOpen} {kind} {start} anchor={pagerRef} {earliest} onpick={go} />
<ActionMenu bind:open={menuOpen} anchor={menuButton} {items} label="Reflection" />
