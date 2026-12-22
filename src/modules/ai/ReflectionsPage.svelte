<!--
  ReflectionsPage: /ai/reflections?kind=day|week|month&date=YYYY-MM-DD. One Reflection as a document
  with the kind control (Day · Week · Month), a pager row (‹ Tue 15 Dec › and a calendar button, both
  opening the picker), the Backlog's line, a strip of the period's parts (a Week's Days, a Month's
  Weeks) or the link to a Day's Week, and the Reflection itself. Kind and date live in the URL; every
  move replaces the history entry, so Back leaves the page and does not walk through dates.
  Keys: ←/→ step, D/W/M switch kind, . the current period, / the picker.
  On the Mac a horizontal two-finger trackpad swipe anywhere on the page steps the period, one per
  stroke (`lib/stroke-pager.ts`): the page follows the first px and slides to the neighbour once the stroke has
  travelled `STROKE_COMMIT_PX`; fingers left is the later period. Over the Day/Week/Month bar the swipe switches the kind.
  On a phone the kind bar sits at the bottom, just above the tab bar (hidden while the keyboard is
  up), and the pager row at the top is a strip; a sideways swipe on either is a fluid pager like the
  Module pager (`lib/swipe-surface.ts`): the document follows the finger with the neighbouring
  period's (or kind's) real page beside it, a fifth of the width or a flick commits, and it
  rubber-bands at an end. The strip steps the period, the kind bar switches Day, Week or Month (its
  pill travels with the page). Both are `data-no-pager`, a swipe on the document still changes
  Module. Toasts keep clear of the kind bar while it shows.
-->
<script lang="ts">
  import { createQuery } from '@tanstack/svelte-query';
  import { flushSync } from 'svelte';
  import BookOpen from '~icons/lucide/book-open';
  import Ellipsis from '~icons/lucide/ellipsis';
  import type { ReflectionKind } from '../../lib/ipc/bindings';
  import { isTypingTarget, overlayOpenIn } from '../../lib/bare-key';
  import { keyboard } from '../../lib/keyboard.svelte';
  import { isMobileOs } from '../../lib/platform';
  import { type SwipeProgress, swipeSurface } from '../../lib/swipe-surface';
  import { defaultWheelBlocked, strokePager } from '../../lib/stroke-pager';
  import { enteringList } from '../../lib/enter-list';
  import { usePageSlot } from '../../lib/router';
  import { revealInScroller } from '../../lib/ui/reveal';
  import { clock } from '../../lib/time/clock.svelte';
  import IconButton from '../../lib/ui/IconButton.svelte';
  import type { MenuItem } from '../../lib/ui/Menu.svelte';
  import PageHeader from '../../lib/ui/PageHeader.svelte';
  import { phoneViewBar } from '../../lib/ui/sheet-open.svelte';
  import { viewport } from '../../lib/viewport.svelte';
  import { moduleContext } from '../../shell/module-context';
  import { router } from '../../shell/router';
  import ActionMenu from './ActionMenu.svelte';
  import { aiRequests } from './ai-requests.svelte';
  import { datesOptions } from './queries';
  import ReflectionBacklog from './ReflectionBacklog.svelte';
  import ReflectionKindBar from './ReflectionKindBar.svelte';
  import { anchorDay, landOn, rememberDay } from './reflection-anchor';
  import { reflectionKey } from './reflection-keys';
  import { viewSpan } from './reflection-marks';
  import ReflectionPager from './ReflectionPager.svelte';
  import ReflectionPane from './ReflectionPane.svelte';
  import ReflectionPicker from './ReflectionPicker.svelte';
  import {
    canStepBack,
    canStepForward,
    KIND_LABEL,
    KIND_ORDER,
    periodLabel,
    periodStartOf,
    resolveView,
    spellsView,
    stepPeriod,
  } from './reflection-period';
  import { useLocalContext } from './reflections-local.svelte';

  const slot = usePageSlot();
  const local = useLocalContext();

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
  const noun = $derived(KIND_LABEL[kind]);
  const label = $derived(periodLabel(kind, start));
  const canBack = $derived(canStepBack(kind, start, earliest));
  const canForward = $derived(canStepForward(kind, start, local.today, local.weekStart));
  /** Goes to a period: kind and date together, replacing the entry so Back leaves the page. */
  function go(to: ReflectionKind, from: string) {
    return router.navigate(`/ai/reflections?kind=${to}&date=${from}`, { replace: true, instant: true });
  }

  // The landing address (bare, or with a date that snaps) is rewritten to the view it shows, in
  // place: no history step, so Back still leaves the page and a copied link names the view.
  $effect(() => {
    if (slot.active && !spellsView(slot.param('kind'), slot.param('date'), view)) void go(kind, start);
  });

  const step = (direction: -1 | 1) => void go(kind, stepPeriod(kind, start, direction));
  // The Day on screen is the anchor a switch of kind keeps near (see `landOn`).
  $effect(() => {
    if (slot.active && kind === 'day') rememberDay(start);
  });
  /** A new kind lands near the Day last looked at (`landOn`), else on a Day with something to read. */
  const landingFor = (to: ReflectionKind) =>
    landOn(kind, start, to, {
      weekStart: local.weekStart,
      anchor: anchorDay(),
      days: dates.data?.days ?? [],
      keptDays: (dates.data?.kept ?? []).filter((k) => k.kind === 'day').map((k) => k.start_date),
      today: local.today,
      hour: clock.now.getHours(),
    });
  const switchKind = (to: ReflectionKind) => {
    if (to === kind) return;
    void go(to, landingFor(to));
  };
  const toCurrent = () => void go(kind, periodStartOf(kind, local.today, local.weekStart));

  let pickerOpen = $state(false);
  let pagerRef = $state<HTMLElement | null>(null);
  let menuOpen = $state(false);
  let menuButton = $state<HTMLButtonElement | null>(null);
  let items = $state<MenuItem[]>([]);
  let root = $state<HTMLElement | null>(null);
  /** The moving track: the current period's page and, during a swipe, its neighbour beside it. */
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
  // open, or at an end (`strokePager`, `lib/stroke-pager.ts`).
  const idle = (e: WheelEvent, page: HTMLElement, own = false) =>
    !slot.active ||
    pickerOpen ||
    menuOpen ||
    overlayOpenIn(document) ||
    defaultWheelBlocked(e, page, { ownNoPager: own });
  const onBar = (e: WheelEvent) => e.target instanceof Element && e.target.closest('[data-kind-swipe]') !== null;
  const kindAt = () => KIND_ORDER.indexOf(kind);
  const periodStroke = strokePager({
    surface: () => body,
    neighbours: () => ({ prev: canBack, next: canForward }),
    onstep: step,
    blocked: (e, page) => onBar(e) || idle(e, page),
  });
  const kindStroke = strokePager({
    surface: () => body,
    neighbours: () => ({ prev: kindAt() > 0, next: kindAt() < KIND_ORDER.length - 1 }),
    onstep: (dir) => {
      const to = KIND_ORDER[kindAt() + dir];
      if (to) switchKind(to);
    },
    // The bar sits in a `data-no-pager` region of its own: that is no reason to stay out.
    blocked: (e, bar) => idle(e, bar, true),
  });

  // --- Phone swipe -----------------------------------------------------------------------------
  // A sideways drag on the pager strip steps the period, one on the kind bar switches the kind; either
  // moves the document with the finger and the neighbouring page beside it (`swipeSurface`). The
  // pages in the track are frozen at their sides while it runs (as the Module pager's `shown`), so
  // the step changes the address without a page moving.
  interface Pane {
    kind: ReflectionKind;
    start: string;
    /** -1 left of the current page, 0 the current, 1 right of it. */
    side: -1 | 0 | 1;
  }
  type Target = { kind: ReflectionKind; start: string };
  const paneKey = (p: Target) => `${p.kind}:${p.start}`;
  let frozen = $state.raw<Pane[] | null>(null);
  const panes = $derived<Pane[]>(frozen ?? [{ kind, start, side: 0 }]);
  const currentKey = $derived(paneKey({ kind, start }));
  /** Where the page is while the kind bar's swipe drags or settles it: its pill follows. */
  let kindProgress = $state.raw<SwipeProgress | null>(null);

  /** The period a swipe on the strip leads to: the one before or after, where stepping is allowed. */
  const periodTarget = (dir: -1 | 1): Target | null =>
    (dir === 1 ? canForward : canBack) ? { kind, start: stepPeriod(kind, start, dir) } : null;
  /** The kind a swipe on the kind bar leads to: Day, Week, Month in order, landing as a tap on it would. */
  const kindTarget = (dir: -1 | 1): Target | null => {
    const to = KIND_ORDER[kindAt() + dir];
    return to ? { kind: to, start: landingFor(to) } : null;
  };

  function swipeOver(target: (dir: -1 | 1) => Target | null, onprogress?: (p: SwipeProgress | null) => void) {
    return swipeSurface({
      track: () => body,
      neighbours: () => ({ prev: target(-1) !== null, next: target(1) !== null }),
      enabled: () => viewport.isPhone && slot.active,
      edge: false,
      block: { ownNoPager: true },
      show: (dir) => {
        const base = frozen ?? [{ kind, start, side: 0 as const }];
        if (base.some((p) => p.side === dir)) return void (frozen = base);
        const to = target(dir);
        if (!to) return;
        frozen = [...base, { ...to, side: dir }].sort((a, b) => a.side - b.side);
      },
      onstep: async (dir) => {
        const to = frozen?.find((p) => p.side === dir) ?? target(dir);
        if (!to) return false;
        await go(to.kind, to.start);
        flushSync(() => (frozen = null));
      },
      onrest: () => (frozen = null),
      onprogress,
    });
  }
  const periodTouch = swipeOver(periodTarget);
  const kindTouch = swipeOver(kindTarget, (p) => (kindProgress = p));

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

<div bind:this={root} class="flex h-full min-h-0 flex-col" {@attach isMobileOs ? undefined : periodStroke}>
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
      <div data-kind-swipe class="contents" {@attach isMobileOs ? undefined : kindStroke}>
        <ReflectionKindBar {kind} onchange={switchKind} />
      </div>
    {/if}
    <div class="contents" {@attach periodTouch}>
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
  </div>

  <ReflectionBacklog />

  <div class="relative min-h-0 flex-1 overflow-x-clip">
    <div bind:this={body} class="relative h-full">
      {#each panes as pane (paneKey(pane))}
        {@const live = paneKey(pane) === currentKey}
        <div
          class="absolute top-0 h-full w-full overflow-y-auto px-(--pad) pt-2 pb-10"
          style:left={pane.side === 0 ? undefined : `${pane.side * 100}%`}
          inert={!live}
          aria-hidden={live ? undefined : true}
        >
          <ReflectionPane kind={pane.kind} start={pane.start} {live} onopen={go} onask={ask} bind:items />
        </div>
      {/each}
    </div>
  </div>
  {#if kindBarShown}
    <div class="contents" {@attach kindTouch}>
      <ReflectionKindBar {kind} onchange={switchKind} progress={kindProgress} />
    </div>
  {/if}
</div>

<ReflectionPicker bind:open={pickerOpen} {kind} {start} anchor={pagerRef} {earliest} onpick={(k, d) => void go(k, d)} />
<ActionMenu bind:open={menuOpen} anchor={menuButton} {items} label="Reflection" />
