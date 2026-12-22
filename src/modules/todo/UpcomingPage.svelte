<!--
  UpcomingPage: dated Tasks from today on, every day listed (empty days as dimmed headings) under a
  day heading (serif on a phone), Overdue on top (with Reschedule, like Today). "Group:" at the right regroups
  them by Priority or List instead (remembered); the week strip shows only grouped by Day.
  The list covers INITIAL_DAYS and grows by EXTEND_DAYS each time you scroll to its end, never past
  MAX_DAYS (a busy day further out is still listed). A sticky strip above (the week, or the month
  grid) follows the list: the day at the top of the list is the highlighted one (`dayAtTop`) and its
  week and month are shown. Picking a day in the strip or grid scrolls the list to it, and the
  highlight stays on it until you scroll or press a key yourself (the clamp at the list's end cannot
  pull it back). On Mac and web the month label and ‹ Today › sit under the big title and move to the
  top bar as it scrolls away; the strip and the current day heading stay pinned. "Add to this day"
  on a phone is shown on days with Tasks and on the picked day (a Mac shows "Add task" under every
  day, empty ones too), and dragging a Task onto a day sets its date. Midnight rolls the page over by
  itself.
-->
<script lang="ts">
  import { createQuery } from '@tanstack/svelte-query';
  import { onMount, tick } from 'svelte';
  import type { GroupBy } from '../../lib/ipc/bindings';
  import EmptyLine from '../../lib/ui/EmptyLine.svelte';
  import ErrorBanner from '../../lib/ui/ErrorBanner.svelte';
  import PageHeader from '../../lib/ui/PageHeader.svelte';
  import PageTitle from '../../lib/ui/PageTitle.svelte';
  import { prefersReducedMotion } from '../../lib/ui/reduced-motion';
  import { viewport } from '../../lib/viewport.svelte';
  import TodoActions from './TodoActions.svelte';
  import Skeleton from '../../lib/ui/Skeleton.svelte';
  import { GROUP_OPTIONS, GROUP_PREF_KEYS } from './arrange';
  import { todoClock } from './clock.svelte';
  import { todoPrefs } from './prefs.svelte';
  import { savePreference, upcomingQuery } from './queries';
  import { useSidebar } from './sidebar.svelte';
  import MonthButton from './MonthButton.svelte';
  import TaskGroups from './TaskGroups.svelte';
  import {
    dayAtTop,
    EXTEND_DAYS,
    extraToReach,
    horizonEnd,
    INITIAL_DAYS,
    lastPickable,
    MAX_DAYS,
    upcomingAddLabel,
    upcomingAddShown,
    weekStep,
    withEmptyDays,
  } from './upcoming-days';
  import ViewOptions from './ViewOptions.svelte';
  import { VIEW_ICONS } from './view-icons';
  import WeekNav from './WeekNav.svelte';
  import WeekStrip from './WeekStrip.svelte';
  import RescheduleLink from './RescheduleLink.svelte';

  /** Frames to wait for a scroll to stop (about two seconds), and the error left alone. */
  const SETTLE_FRAMES = 120;
  const RESTING_SLOP_PX = 3;
  /** Mac and web: a pinned day heading tucks this much of its top padding under the strip. */
  const PIN_TUCK_PX = 12;

  /** The big title has scrolled out: the top bar's small one fades in. */
  let titleOut = $state(false);

  const upcoming = createQuery(() => upcomingQuery(todoClock.today));
  const sidebar = useSidebar();

  const view = $derived(upcoming.data);
  const byDay = $derived(view?.group_by === 'day');
  const busy = $derived(
    new Set(
      view?.groups.flatMap((g) => (g.key.kind === 'day' && g.tasks.length > 0 ? [g.key.date] : [])),
    ),
  );
  const last = $derived(lastPickable(todoClock.today));

  /** The highlighted day: the picked one, then whichever is at the top as the list scrolls. */
  let selected = $state<string | null>(todoClock.today);
  /** The day last picked in the strip: it shows "Add to this day" even when empty. */
  let picked = $state<string | null>(null);
  // Midnight can make the highlighted day past.
  $effect(() => {
    if (selected !== null && selected < todoClock.today) selected = todoClock.today;
  });

  // The month grid, opened by the month label (under the title, in the top bar or on a phone's strip).
  let gridOpen = $state(false);
  let gridMonth = $state('');
  const labelDate = $derived(gridOpen && gridMonth ? gridMonth : (selected ?? todoClock.today));
  const prevWeek = $derived(
    weekStep(todoClock.today, selected, -1, todoPrefs.weekStart, last),
  );
  const nextWeek = $derived(weekStep(todoClock.today, selected, 1, todoPrefs.weekStart, last));

  /** Days added to the first INITIAL_DAYS by scrolling or picking. */
  let extra = $state(0);
  const through = $derived(horizonEnd(todoClock.today, extra));
  const atMax = $derived(INITIAL_DAYS + extra >= MAX_DAYS - 1);

  const groups = $derived(
    byDay ? withEmptyDays(view?.groups ?? [], todoClock.today, through) : (view?.groups ?? []),
  );

  function reach(date: string) {
    extra = extraToReach(todoClock.today, date, extra);
  }

  let column = $state<HTMLElement | null>(null);
  let header = $state<HTMLElement | null>(null);
  let sentinel = $state<HTMLElement | null>(null);
  let scroller = $state<HTMLElement | Window | null>(null);
  /**
   * The day last picked: while set, the list's own scrolling (the smooth scroll to it, or the
   * clamp at the end of the list) does not move the highlight. The person's own scroll or key
   * ends it, so it needs no `scrollend` (not every WebView has one) and no timer.
   */
  let hold: string | null = null;
  /** Where the sticky header's lower edge sits below the top of the scroller. */
  let stuck = 72;
  /** Where a day's section rests when scrolled to, below the top of the scroller. */
  let groupTop = $state(80);

  const scrollParent = (el: HTMLElement): HTMLElement | Window => {
    for (let p = el.parentElement; p; p = p.parentElement) {
      if (/(auto|scroll|overlay)/.test(getComputedStyle(p).overflowY)) return p;
    }
    return window;
  };

  function measure() {
    if (!header) return;
    stuck = viewport.isPhone ? 56 + header.offsetHeight : header.offsetHeight;
    groupTop = viewport.isPhone ? stuck + 8 : stuck - PIN_TUCK_PX;
  }

  // The highlighted day is the one at the top of the list, just under the sticky header. On Mac and
  // web it is read once per frame while the list scrolls (`dayAtTop` looks at a few sections of the
  // 730); a phone watches a one-pixel band instead (below).
  let spyFrame = 0;
  /** The day sections in list order, found again only after the days change. */
  let sections: NodeListOf<HTMLElement> | null = null;
  function spy() {
    spyFrame = 0;
    if (viewport.isPhone || hold !== null || !column || !byDay) return;
    sections ??= column.querySelectorAll<HTMLElement>('section[id^="upcoming-"]');
    const found = sections;
    const at = dayAtTop(
      found.length,
      (i) => found[i]?.getBoundingClientRect().top ?? 0,
      scrollerTop() + stuck + 8,
    );
    const date = at === null ? '' : (found[at]?.id.slice('upcoming-'.length) ?? '');
    if (date !== '' && date >= todoClock.today) selected = date;
  }
  const onscroll = () => {
    spyFrame ||= requestAnimationFrame(spy);
  };

  const letGo = () => {
    hold = null;
  };

  const frame = () => new Promise<void>((done) => requestAnimationFrame(() => done()));
  const scrollerTop = () => (scroller instanceof HTMLElement ? scroller.getBoundingClientRect().top : 0);
  const scrollTopNow = () =>
    scroller instanceof HTMLElement ? scroller.scrollTop : window.scrollY;

  /** How far the day's heading sits below where it should rest (just under the sticky header). */
  const restingError = (el: Element) => el.getBoundingClientRect().top - (scrollerTop() + groupTop);

  async function pick(date: string) {
    reach(date);
    selected = date;
    picked = date;
    hold = date;
    // Days added by reach() and a grid that has just closed change the layout: let both land, and
    // read the header's new height, before the scroll computes where "the top" is.
    await tick();
    await frame();
    await frame();
    measure();
    await tick();
    const el = document.getElementById(`upcoming-${date}`);
    if (!el) return;
    const smooth = !prefersReducedMotion();
    el.scrollIntoView({ block: 'start', behavior: smooth ? 'smooth' : 'auto' });
    // Once the scroll has stopped (the position the same for three frames; not every WebView has
    // `scrollend`), put the heading right if layout shifted under it.
    let still = 0;
    let before = scrollTopNow();
    for (let n = 0; n < SETTLE_FRAMES && still < 3; n++) {
      await frame();
      const now = scrollTopNow();
      still = now === before ? still + 1 : 0;
      before = now;
    }
    const error = restingError(el);
    if (Math.abs(error) > RESTING_SLOP_PX) {
      if (scroller instanceof HTMLElement) scroller.scrollBy({ top: error, behavior: 'auto' });
      else window.scrollBy({ top: error, behavior: 'auto' });
    }
  }

  onMount(() => {
    if (!column) return;
    const parent = scrollParent(column);
    const events = ['wheel', 'touchstart', 'pointerdown', 'keydown'] as const;
    for (const name of events) parent.addEventListener(name, letGo, { passive: true });
    parent.addEventListener('scroll', onscroll, { passive: true });
    scroller = parent;
    const resize = new ResizeObserver(measure);
    if (header) resize.observe(header);
    measure();
    return () => {
      for (const name of events) parent.removeEventListener(name, letGo);
      parent.removeEventListener('scroll', onscroll);
      cancelAnimationFrame(spyFrame);
      resize.disconnect();
    };
  });

  // New sections (another grouping, more days, a fresh read) can change which day is at the top.
  $effect(() => {
    void groups;
    sections = null;
    if (scroller !== null) onscroll();
  });

  // A phone's spy: the day whose section crosses a one-pixel band just under the sticky header. The
  // browser reports when a section enters it, so nothing is measured per scroll frame. Sections are
  // contiguous, so one is always in the band (730 days stay cheap).
  $effect(() => {
    void groups;
    const root = scroller;
    if (!viewport.isPhone || !column || !byDay || root === null) return;
    const height = root instanceof HTMLElement ? root.clientHeight : window.innerHeight;
    const below = Math.max(0, height - groupTop - 1);
    const watch = new IntersectionObserver(
      (entries) => {
        if (hold !== null) return;
        for (const e of entries) {
          const date = e.isIntersecting ? e.target.id.slice('upcoming-'.length) : '';
          if (date >= todoClock.today && date !== '') selected = date;
        }
      },
      { root: root instanceof HTMLElement ? root : null, rootMargin: `-${groupTop}px 0px -${below}px 0px` },
    );
    for (const el of column.querySelectorAll('section[id^="upcoming-"]')) watch.observe(el);
    return () => watch.disconnect();
  });

  // The list grows when its end comes near; a new observer per length also fires for an end that
  // is still in view after growing, so a tall screen fills up.
  $effect(() => {
    void through;
    if (!sentinel || !byDay || atMax) return;
    const watch = new IntersectionObserver(
      (entries) => {
        if (entries.some((e) => e.isIntersecting)) extra += EXTEND_DAYS;
      },
      { rootMargin: '0px 0px 600px 0px' },
    );
    watch.observe(sentinel);
    return () => watch.disconnect();
  });
</script>

{#snippet grouping(groupBy: GroupBy)}
  <ViewOptions
    class="justify-end {groupBy === 'day' ? 'mt-1' : ''}"
    {groupBy}
    groupOptions={GROUP_OPTIONS.upcoming}
    ongroup={(next) => void savePreference(GROUP_PREF_KEYS.upcoming, next)}
  />
{/snippet}
{#snippet weekNav()}
  <WeekNav prev={prevWeek} next={nextWeek} today={todoClock.today} onpick={(date) => void pick(date)} />
{/snippet}

<PageHeader title="Upcoming" icon={VIEW_ICONS.upcoming} hue="--hue-todo" moduleActions {titleOut}>
  {#snippet actions()}
    {#if titleOut && byDay}{@render weekNav()}{/if}
    <TodoActions />
  {/snippet}
  {#snippet subline()}
    {#if byDay}<MonthButton date={labelDate} open={gridOpen} quiet ontoggle={(next) => (gridOpen = next)} />{/if}
  {/snippet}
</PageHeader>
<div class="page-column" bind:this={column} style="--group-top: {groupTop}px; --pin-top: {groupTop}px">
  <PageTitle title="Upcoming" icon={VIEW_ICONS.upcoming} bind:out={titleOut}>
    {#snippet sub()}
      {#if byDay}
        <div class="flex items-center justify-between gap-2 pt-1">
          <MonthButton date={labelDate} open={gridOpen} ontoggle={(next) => (gridOpen = next)} />
          {@render weekNav()}
        </div>
      {/if}
    {/snippet}
  </PageTitle>
  <div bind:this={header} class="sticky top-0 z-10 mb-2 bg-bg phone:top-14">
    {#if byDay || view === undefined}
      <WeekStrip
        today={todoClock.today}
        weekStart={todoPrefs.weekStart}
        {last}
        {busy}
        {selected}
        bind:open={gridOpen}
        bind:gridMonth
        onpick={(date) => void pick(date)}
        onexpand={() => (hold = selected)}
      />
    {/if}
    {#if view && viewport.isPhone}
      {@render grouping(view.group_by)}
    {/if}
  </div>
  <!-- Mac and web: the Group control scrolls with the list, so it never sits on the pinned strip. -->
  {#if view && !viewport.isPhone}
    {@render grouping(view.group_by)}
  {/if}

  {#if upcoming.isPending}
    <div class="flex flex-col gap-3 py-2">
      <Skeleton class="h-5 w-64" />
      <Skeleton class="h-5 w-48" />
    </div>
  {:else if upcoming.isError}
    <ErrorBanner message="Upcoming couldn't load." error={upcoming.error} onretry={() => upcoming.refetch()} />
  {:else if view}
    {#if view.groups.length === 0}
      <EmptyLine>Nothing coming up. Tasks with a date from today on appear here.</EmptyLine>
    {/if}

    <TaskGroups
      nested={false}
      {groups}
      today={todoClock.today}
      lists={sidebar.lists}
      showList
      todayAsDay
      dimEmpty
      dateView={!viewport.isPhone}
      addShown={(g) => upcomingAddShown(g, picked, viewport.isPhone)}
      hideDate={(g) => g.key.kind === 'day'}
      addLabel={(g) => upcomingAddLabel(g, viewport.isPhone)}
    >
      {#snippet overdueActions()}
        <RescheduleLink tasks={groups.find((g) => g.key.kind === 'overdue')?.tasks ?? []} />
      {/snippet}
    </TaskGroups>
    <div bind:this={sentinel} aria-hidden="true"></div>
  {/if}
</div>

