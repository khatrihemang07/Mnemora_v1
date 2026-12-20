<!--
  ReflectionsPage: /ai/reflections?kind=day|week|month&date=YYYY-MM-DD. One Reflection as a document
  with the kind control (Day · Week · Month), a pager row (‹ Tue 15 Dec › and a calendar button, both
  opening the picker), the Backlog's line, a strip of the period's parts (a Week's Days, a Month's
  Weeks) or the link to a Day's Week, and the Reflection itself. Kind and date live in the URL; every
  move replaces the history entry, so Back leaves the page and does not walk through dates.
  Keys: ←/→ step, D/W/M switch kind, . the current period, / the picker.
  On the Mac a horizontal two-finger trackpad swipe anywhere on the page steps the period, once per
  gesture (`lib/wheel-pager.ts`): the page follows the fingers and slides to the neighbour past a third or on a
  flick; fingers left is the later period. Over the Day/Week/Month bar the swipe switches the kind.
  On a phone the kind bar sits at the bottom, just above the tab bar (hidden while the keyboard is
  up), and the pager row at the top is a strip whose swipe steps the period; both are `data-no-pager`,
  a swipe on the document still changes Module. Toasts keep clear of the kind bar while it shows.
-->
<script lang="ts">
  import { createQuery } from '@tanstack/svelte-query';
  import BookOpen from '~icons/lucide/book-open';
  import ChevronRight from '~icons/lucide/chevron-right';
  import Ellipsis from '~icons/lucide/ellipsis';
  import type { ReflectionKind } from '../../lib/ipc/bindings';
  import { isTypingTarget, overlayOpenIn } from '../../lib/bare-key';
  import { keyboard } from '../../lib/keyboard.svelte';
  import { isMobileOs } from '../../lib/platform';
  import { defaultWheelBlocked, wheelPager } from '../../lib/wheel-pager';
  import { enteringList } from '../../lib/enter-list';
  import { usePageSlot } from '../../lib/router';
  import { revealInScroller } from '../../lib/ui/reveal';
  import { clock } from '../../lib/time/clock.svelte';
  import IconButton from '../../lib/ui/IconButton.svelte';
  import type { MenuItem } from '../../lib/ui/Menu.svelte';
  import PageHeader from '../../lib/ui/PageHeader.svelte';
  import { phoneViewBar } from '../../lib/ui/sheet-open.svelte';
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
  import { anchorDay, landOn, rememberDay } from './reflection-anchor';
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
    KIND_ORDER,
    periodLabel,
    periodStartOf,
    resolveView,
    spellsView,
    stepPeriod,
    weekdayOf,
    weekOfLabel,
    weeksOfMonth,
  } from './reflection-period';
  import { reflectionsBar } from './reflection-text';
  import { useLocalContext } from './reflections-local.svelte';
  import ReflectionView from './ReflectionView.svelte';

  /** A phone's 44px hit area around a line of text, with no change to the layout. */
  const HIT = 'phone:-my-3 phone:inline-block phone:px-2 phone:-mx-2 phone:py-3';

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

  /** Goes to a period: kind and date together, replacing the entry so Back leaves the page. */
  function go(to: ReflectionKind, from: string) {
    void router.navigate(`/ai/reflections?kind=${to}&date=${from}`, { replace: true, instant: true });
  }

  // The landing address (bare, or with a date that snaps) is rewritten to the view it shows, in
  // place: no history step, so Back still leaves the page and a copied link names the view.
  $effect(() => {
    if (slot.active && !spellsView(slot.param('kind'), slot.param('date'), view)) go(kind, start);
  });

  const step = (direction: -1 | 1) => go(kind, stepPeriod(kind, start, direction));
  // The Day on screen is the anchor a switch of kind keeps near (see `landOn`).
  $effect(() => {
    if (slot.active && kind === 'day') rememberDay(start);
  });
  /** A new kind lands near the Day last looked at (`landOn`), else on a Day with something to read. */
  const switchKind = (to: ReflectionKind) => {
    if (to === kind) return;
    go(
      to,
      landOn(kind, start, to, {
        weekStart: local.weekStart,
        anchor: anchorDay(),
        days: dates.data?.days ?? [],
        keptDays: (dates.data?.kept ?? []).filter((k) => k.kind === 'day').map((k) => k.start_date),
        today: local.today,
        hour: clock.now.getHours(),
      }),
    );
  };
  const toCurrent = () => go(kind, periodStartOf(kind, local.today, local.weekStart));

  let pickerOpen = $state(false);
  let pagerRef = $state<HTMLElement | null>(null);
  let menuOpen = $state(false);
  let menuButton = $state<HTMLButtonElement | null>(null);
  let items = $state<MenuItem[]>([]);
  let root = $state<HTMLElement | null>(null);
  let body = $state<HTMLElement | null>(null);

  /** The phone's kind bar shows at the bottom, except while the keyboard is up (as the tab bar). */
  const kindBarShown = $derived(viewport.isPhone && !keyboard.open);

  // Toasts keep clear of the kind bar while it shows.
  $effect(() => {
    phoneViewBar.shown = slot.active && kindBarShown;
    return () => {
      phoneViewBar.shown = false;
    };
  });

  // --- Mac trackpad ----------------------------------------------------------------------------
  // A two-finger sideways swipe drags the page with the fingers and steps the period (fingers
  // left: the later one, whatever the scroll-direction setting); over the Day/Week/Month bar it
  // switches the kind instead. Left alone: over sideways-scrolling content, text fields, anything
  // open, or at an end (`wheelPager`, `lib/wheel-pager.ts`).
  const idle = (e: WheelEvent, page: HTMLElement) =>
    !slot.active || pickerOpen || menuOpen || overlayOpenIn(document) || defaultWheelBlocked(e, page);
  const onBar = (e: WheelEvent) => e.target instanceof Element && e.target.closest('[data-kind-swipe]') !== null;
  const kindAt = () => KIND_ORDER.indexOf(kind);
  const periodSwipe = wheelPager({
    axis: 'x',
    surface: () => body,
    neighbours: () => ({ prev: canBack, next: canForward }),
    onstep: step,
    blocked: (e, page) => onBar(e) || idle(e, page),
  });
  const kindSwipe = wheelPager({
    axis: 'x',
    surface: () => body,
    neighbours: () => ({ prev: kindAt() > 0, next: kindAt() < KIND_ORDER.length - 1 }),
    onstep: (dir) => {
      const to = KIND_ORDER[kindAt() + dir];
      if (to) switchKind(to);
    },
    blocked: idle,
  });

  function ask(text: string) {
    aiRequests.askAbout(text);
    moduleContext.navigate('/ai');
  }

  function onkeydown(e: KeyboardEvent) {
    if (!slot.active) return;
    // ↑ or ↓ with nothing focused lands on the first Next item.
    if (enteringList(e)) {
      const first = root?.querySelector<HTMLElement>('[data-row-group="next"]');
      if (first) {
        e.preventDefault();
        first.focus({ preventScroll: true });
        revealInScroller(first);
      }
      return;
    }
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

<!-- Always drawn (hidden and inert while there is no Reflection) so the header keeps its height and the pager row does not move between a kept period and a missing one. -->
{#snippet menu()}
  <IconButton
    icon={Ellipsis}
    label="Reflection menu"
    variant="ghost"
    class="phone:size-11 {items.length > 0 ? '' : 'invisible'}"
    disabled={items.length === 0}
    bind:ref={menuButton}
    onclick={() => (menuOpen = true)}
  />
{/snippet}

<div bind:this={root} class="flex h-full min-h-0 flex-col" {@attach isMobileOs ? undefined : periodSwipe}>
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
    {#if !viewport.isPhone}
      <div data-kind-swipe class="contents" {@attach isMobileOs ? undefined : kindSwipe}>
        <ReflectionKindBar {kind} onchange={switchKind} />
      </div>
    {/if}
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

  <ReflectionBacklog />

  <div bind:this={body} class="min-h-0 flex-1 overflow-y-auto px-(--pad) pt-2 pb-10">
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
        <ReflectionParts {parts} label={partsLabel} onopen={go} />
      {:else if kind === 'day'}
        <div class="flex justify-center">
          <TextLink
            class="inline-flex items-center gap-0.5 text-sm text-muted phone:-my-3 phone:py-3"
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
  {#if kindBarShown}<ReflectionKindBar {kind} onchange={switchKind} />{/if}
</div>

<ReflectionPicker bind:open={pickerOpen} {kind} {start} anchor={pagerRef} {earliest} onpick={go} />
<ActionMenu bind:open={menuOpen} anchor={menuButton} {items} label="Reflection" />
