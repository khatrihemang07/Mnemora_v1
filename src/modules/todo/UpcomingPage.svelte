<!--
  UpcomingPage: dated Tasks from today on, every day listed (empty days as dimmed headings) under a
  serif day heading, Overdue on top (with Reschedule, like Today). "Group:" at the right regroups
  them by Priority or List instead (remembered); the week strip shows only grouped by Day.
  The list covers INITIAL_DAYS and grows by EXTEND_DAYS each time you scroll to its end, never past
  MAX_DAYS (a busy day further out is still listed). A sticky strip above (month label, week, month
  grid) follows the list: the day at the top of the screen is the highlighted one and its week is
  shown. Picking a day in the strip or grid scrolls the list to it; while that scroll runs the list
  does not move the highlight. "Add to this day" is shown on days with Tasks and on the picked day,
  and dragging a Task onto a day sets its date. Midnight rolls the page over by itself.
-->
<script lang="ts">
  import { createQuery } from '@tanstack/svelte-query';
  import { onMount, tick } from 'svelte';
  import EmptyLine from '../../lib/ui/EmptyLine.svelte';
  import ErrorBanner from '../../lib/ui/ErrorBanner.svelte';
  import PageHeader from '../../lib/ui/PageHeader.svelte';
  import { prefersReducedMotion } from '../../lib/ui/reduced-motion';
  import { daysBetween } from '../../lib/ui/when-grid';
  import { viewport } from '../../lib/viewport.svelte';
  import TodoActions from './TodoActions.svelte';
  import Skeleton from '../../lib/ui/Skeleton.svelte';
  import { GROUP_OPTIONS, GROUP_PREF_KEYS } from './arrange';
  import { todoClock } from './clock.svelte';
  import { todoPrefs } from './prefs.svelte';
  import { savePreference, upcomingQuery } from './queries';
  import { useSidebar } from './sidebar.svelte';
  import TaskGroups from './TaskGroups.svelte';
  import {
    EXTEND_DAYS,
    horizonEnd,
    INITIAL_DAYS,
    lastPickable,
    MAX_DAYS,
    topmostDay,
    withEmptyDays,
  } from './upcoming-days';
  import ViewOptions from './ViewOptions.svelte';
  import { VIEW_ICONS } from './view-icons';
  import WeekStrip from './WeekStrip.svelte';
  import RescheduleLink from './RescheduleLink.svelte';

  /** A programmatic scroll is given this long to report `scrollend` before the list follows again. */
  const SCROLL_SETTLE_MS = 900;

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

  /** Days added to the first INITIAL_DAYS by scrolling or picking. */
  let extra = $state(0);
  const through = $derived(horizonEnd(todoClock.today, extra));
  const atMax = $derived(INITIAL_DAYS + extra >= MAX_DAYS - 1);

  const groups = $derived(
    byDay ? withEmptyDays(view?.groups ?? [], todoClock.today, through) : (view?.groups ?? []),
  );

  function reach(date: string) {
    const need = daysBetween(todoClock.today, date) - INITIAL_DAYS;
    if (need > extra) extra = Math.ceil(need / EXTEND_DAYS) * EXTEND_DAYS;
  }

  let column = $state<HTMLElement | null>(null);
  let header = $state<HTMLElement | null>(null);
  let sentinel = $state<HTMLElement | null>(null);
  let scroller: HTMLElement | Window | null = null;
  let programmatic = false;
  let settleTimer = 0;
  let frame = 0;
  /** Where the sticky header's lower edge sits below the top of the scroller, plus a gap. */
  let groupTop = $state(80);

  const scrollParent = (el: HTMLElement): HTMLElement | Window => {
    for (let p = el.parentElement; p; p = p.parentElement) {
      if (/(auto|scroll|overlay)/.test(getComputedStyle(p).overflowY)) return p;
    }
    return window;
  };
  const scrollerTop = () => (scroller instanceof HTMLElement ? scroller.getBoundingClientRect().top : 0);

  function measure() {
    if (!header) return;
    const pad = viewport.isPhone ? 0 : Number.parseFloat(getComputedStyle(header).paddingTop) || 0;
    const stuck = viewport.isPhone ? 56 + header.offsetHeight : header.offsetHeight - pad;
    groupTop = stuck + 8;
  }

  /** The highlighted day follows the day heading at the top of the list. */
  function follow() {
    frame = 0;
    if (programmatic || !byDay || !column) return;
    const line = scrollerTop() + groupTop;
    const tops = [...column.querySelectorAll<HTMLElement>('section[id^="upcoming-"]')].map((el) => ({
      date: el.id.slice('upcoming-'.length),
      top: el.getBoundingClientRect().top,
    }));
    const date = topmostDay(tops, line + 1);
    if (date !== null && date >= todoClock.today) selected = date;
  }

  function onscroll() {
    if (!frame) frame = requestAnimationFrame(follow);
  }

  function release() {
    clearTimeout(settleTimer);
    programmatic = false;
  }

  async function pick(date: string) {
    reach(date);
    selected = date;
    picked = date;
    programmatic = true;
    clearTimeout(settleTimer);
    settleTimer = window.setTimeout(release, SCROLL_SETTLE_MS);
    await tick();
    document.getElementById(`upcoming-${date}`)?.scrollIntoView({
      block: 'start',
      behavior: prefersReducedMotion() ? 'auto' : 'smooth',
    });
  }

  onMount(() => {
    if (!column) return;
    scroller = scrollParent(column);
    scroller.addEventListener('scroll', onscroll, { passive: true });
    scroller.addEventListener('scrollend', release);
    const resize = new ResizeObserver(measure);
    if (header) resize.observe(header);
    measure();
    return () => {
      scroller?.removeEventListener('scroll', onscroll);
      scroller?.removeEventListener('scrollend', release);
      resize.disconnect();
      cancelAnimationFrame(frame);
      clearTimeout(settleTimer);
    };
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

<PageHeader title="Upcoming" icon={VIEW_ICONS.upcoming} hue="--hue-todo" moduleActions>
  {#snippet actions()}<TodoActions />{/snippet}
</PageHeader>
<div class="page-column" bind:this={column} style="--group-top: {groupTop}px">
  <div
    bind:this={header}
    class="sticky -top-(--pad) z-10 -mt-(--pad) mb-2 bg-bg pt-(--pad) phone:top-14 phone:mt-0 phone:pt-0"
  >
    {#if byDay || view === undefined}
      <WeekStrip
        today={todoClock.today}
        weekStart={todoPrefs.weekStart}
        {last}
        {busy}
        {selected}
        onpick={(date) => void pick(date)}
      />
    {/if}
    {#if view}
      <ViewOptions
        class="justify-end {byDay ? 'mt-1' : ''}"
        groupBy={view.group_by}
        groupOptions={GROUP_OPTIONS.upcoming}
        ongroup={(next) => void savePreference(GROUP_PREF_KEYS.upcoming, next)}
      />
    {/if}
  </div>

  {#if upcoming.isPending}
    <div class="flex flex-col gap-3 py-2">
      <Skeleton class="h-5 w-64" />
      <Skeleton class="h-5 w-48" />
    </div>
  {:else if upcoming.isError}
    <ErrorBanner message="Upcoming couldn't load." error={upcoming.error} onretry={() => upcoming.refetch()} />
  {:else if view}
    {#if groups.length === 0}
      <EmptyLine>Nothing coming up. Tasks with a date from today on appear here.</EmptyLine>
    {/if}

    <TaskGroups
      {groups}
      today={todoClock.today}
      lists={sidebar.lists}
      showList
      todayAsDay
      dimEmpty
      addShown={(g) => g.key.kind !== 'day' || g.tasks.length > 0 || g.key.date === picked}
      hideDate={(g) => g.key.kind === 'day'}
      addLabel={(g) => (g.key.kind === 'day' ? 'Add to this day' : 'New task')}
    >
      {#snippet overdueActions()}
        <RescheduleLink />
      {/snippet}
    </TaskGroups>
    <div bind:this={sentinel} aria-hidden="true"></div>
  {/if}
</div>

