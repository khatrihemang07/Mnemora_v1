<!--
  JournalPage: the feed of dated Pages with the composer docked below, read like a chat: oldest at
  the top, newest at the bottom beside the composer, future Pages below Today. The Journal opens
  with Today's header at the top of the view; older Pages load when you scroll up (the view stays
  put), newer ones when you scroll down. Each jump pill sits at the edge it points to: "↓ Today"
  at the bottom when you are far in the past, "↑ Today" at the top when far in the future, and
  "↓ Upcoming (n)" at the bottom while on Today with future Pages. When the view is at the end, any
  change from another device (sync) to a loaded Page keeps it at the end. When it was scrolled up
  the view stays put (a change on another day does nothing) and new Entries on Today show
  "↓ New entries (n)", which takes the bottom spot from "↓ Today" until they are seen; clicking it
  puts the first of them at the top of the view, under the pinned header, so as many as fit show
  (`RemoteWatch`; this device's own writes never count). Every floating pill ("Back to
  results" too, the lowest, with a jump pill stacked above it) sits in the right corner: in the
  gutter beside the text column when the window is wide enough, else inside the column's right
  edge (`PageRail`). A hop to Today from over 2 screens away jumps to one screen short of it
  first (`hopPlan`), then glides the last screen, so it never ends in a big snap; with reduced
  motion it lands in one instant jump. A finished Entry is scrolled just into view. The header
  calendar button (⌘G) opens the JournalCalendar, and the header also shows other Modules' top-bar
  buttons (Todo's "New task"). `JournalNav` (context) lets Entry actions and the calendar scroll
  and flash. The header search button (⌘F, or ⌘K's "Search Journal") lays SearchView over the
  feed, which stays mounted underneath so its scroll place survives; opening a result parks the
  search (a "Back to results" pill, ⌘F and Android Back return to it), and every other way out
  clears it. `EntryFocus` (context) is the keyboard ring across Entries: it asks this page to
  scroll an Entry into view and to load older Pages. Requests from outside (⌘N, ⌘K, the Home
  card) arrive through `launcher`. The Journal Preference (Page summaries) and the spellcheck Device
  setting are read here and handed down. The column is as wide as the app-wide `--page-width`.
-->
<script lang="ts">
  import { createInfiniteQuery, createQuery, keepPreviousData } from '@tanstack/svelte-query';
  import { onDestroy, onMount, tick, untrack } from 'svelte';
  import { ACTIVITY_PATH, requestActivityItem } from '../../lib/activity/focus.svelte';
  import ItemHistoryPanel from '../../lib/activity/ItemHistoryPanel.svelte';
  import ArrowDown from '~icons/lucide/arrow-down';
  import ArrowUp from '~icons/lucide/arrow-up';
  import ArrowLeft from '~icons/lucide/arrow-left';
  import CalendarDays from '~icons/lucide/calendar-days';
  import NotebookPen from '~icons/lucide/notebook-pen';
  import Search from '~icons/lucide/search';
  import { events, type Hit } from '../../lib/ipc/bindings';
  import { enteringList } from '../../lib/enter-list';
  import { hasMod, shortcutLabel } from '../../lib/platform';
  import { readCore } from '../../lib/settings/core';
  import { interceptBack, usePageSlot } from '../../lib/router';
  import { moduleContext } from '../../shell/module-context';
  import { useResolveConflict } from '../../shell/resolve-conflict.svelte';
  import { settingsQuery } from '../../lib/settings/queries';
  import { useSpellcheck } from '../../lib/settings/spellcheck';
  import EmptyState from '../../lib/ui/EmptyState.svelte';
  import ErrorBanner from '../../lib/ui/ErrorBanner.svelte';
  import IconButton from '../../lib/ui/IconButton.svelte';
  import PageHeader from '../../lib/ui/PageHeader.svelte';
  import PageRail from '../../lib/ui/PageRail.svelte';
  import Pill from '../../lib/ui/Pill.svelte';
  import { keyboard } from '../../lib/keyboard.svelte';
  import KeyboardBar from '../../lib/ui/KeyboardBar.svelte';
  import Skeleton from '../../lib/ui/Skeleton.svelte';
  import VirtualList from '../../lib/ui/VirtualList.svelte';
  import { clock } from '../../lib/time/clock.svelte';
  import { prefersReducedMotion } from '../../lib/ui/reduced-motion';
  import { viewport } from '../../lib/viewport.svelte';
  import ComposerDock from './ComposerDock.svelte';
  import { type Away, hopPlan, jumpPill, localDateString } from './dates';
  import { Editing, provideEditing } from './editing.svelte';
  import {
    buildFeed,
    commentRange,
    type FeedItem,
    openIndex,
    pageAt,
    pageIndex,
    upcomingCount,
    upcomingIndex,
    withoutEntry,
    newestCommentOf,
  } from './feed';
  import { commentsNotice } from './comments-notice';
  import { feedEntries } from './focus-nav';
  import { EntryFocus, provideFocus } from './focus.svelte';
  import JournalCalendar from './JournalCalendar.svelte';
  import JournalDeleteFollower from './JournalDeleteFollower.svelte';
  import { landsOnOpen, launcher, type JournalRequest } from './launcher.svelte';
  import { JournalNav, provideNav } from './navigation.svelte';
  import GroupLabel from '../../lib/ui/GroupLabel.svelte';
  import PageHeading from './PageHeading.svelte';
  import PageSection from './PageSection.svelte';
  import { pagesQuery } from './queries';
  import { useJournalSource } from '../../lib/router/journal-source';
  import { isAtEnd, RemoteWatch, unseenAfterScroll } from './remote-arrival';
  import { JournalSearch, searchLauncher } from './search.svelte';
  import { readJournal } from './settings';
  import SearchView from './SearchView.svelte';
  import { slashValues } from '../../lib/time/slash-values';
  import UnsavedEntryDialog from './UnsavedEntryDialog.svelte';

  /** Guesses before a row is measured: a header plus a couple of Entries. */
  const resolveConflict = useResolveConflict();
  const PAGE_ESTIMATE_PX = 70;
  const ENTRY_ESTIMATE_PX = 90;
  const MONTH_ESTIMATE_PX = 52;
  /** Most frames the opening scroll waits for the rows above Today to be measured. */
  const OPEN_SETTLE_FRAMES = 10;
  /** The longest a smooth hop back to Today is waited for before it is corrected (~1s). */
  const SMOOTH_SETTLE_FRAMES = 60;
  /** "Far" for a hop to Today: more than this many viewport heights away (see `hopPlan`). */
  const FAR_HOP_SCREENS = 2;
  /** The command palette finishes handing focus back within this long of closing. */
  const PALETTE_CLOSE_MS = 80;

  // Where the feed window starts: null is the newest Pages (the Journal opens on Today); a date is a
  // jump to a far date, which loads only the Pages around it (older below, newer above).
  let anchor = $state<string | null>(null);
  const pages = createInfiniteQuery(() => pagesQuery(anchor));
  const settings = createQuery(() => settingsQuery);
  const core = $derived(readCore(settings.data?.values));
  const timeFormat = $derived(core.timeFormat);
  const prefs = $derived(readJournal(settings.data?.values));
  const spellcheck = useSpellcheck();

  // Which Entry is open for editing, which editor the phone bar drives, and the slash menu formats.
  const editing = new Editing();
  editing.slashValues = () => slashValues(new Date(), core.dateFormat, core.timeFormat);
  provideEditing(editing);
  $effect(() => {
    editing.spellcheck = spellcheck.on;
  });
  // The shared clock ticks only while subscribed; `today` is a string, so it changes only at midnight.
  // Subscribed here, not in an effect, so `clock.now` is fresh before `today` is first read.
  onDestroy(clock.subscribe());
  const today = $derived(localDateString(clock.now));
  const nav = new JournalNav(untrack(() => today));
  provideNav(nav);
  nav.scrollTo = scrollTo;
  const focus = new EntryFocus();
  focus.today = untrack(() => today);
  focus.entries = () => feedEntries(loaded);
  focus.reveal = revealEntry;
  focus.loadOlder = loadOlderNow;
  focus.toToday = goToToday;
  focus.pageInView = dateInView;
  focus.toComposer = () => nav.focusComposer?.();
  provideFocus(focus);
  const search = new JournalSearch();
  let searchView = $state<ReturnType<typeof SearchView> | null>(null);
  onDestroy(() => {
    nav.dispose();
    focus.dispose();
    search.dispose();
  });
  $effect(() => {
    nav.weekStart = core.weekStart;
  });
  // Before the children render, so nothing shows yesterday's "Today" after midnight.
  $effect.pre(() => {
    nav.today = today;
    focus.today = today;
  });

  const loaded = $derived(withoutEntry(pages.data?.pages.flat() ?? [], nav.composingId));
  // Task Comments of the Module the shell offers (none while Todo is off). Loaded for the days the
  // feed shows, so they follow the window; a failed load leaves the lines up, with a notice.
  const source = useJournalSource();
  const contribution = $derived(source?.comments ?? null);
  const timeZone = Intl.DateTimeFormat().resolvedOptions().timeZone;
  const range = $derived(commentRange(loaded, today, !pages.hasPreviousPage, !pages.hasNextPage));
  const comments = createQuery(() => {
    const c = contribution;
    return {
      queryKey: c ? c.key(range.first, range.last) : ['journal', 'comments', 'off'],
      queryFn: () => (c ? c.load(range.first, range.last, timeZone) : Promise.resolve([])),
      enabled: c !== null,
      placeholderData: keepPreviousData,
    };
  });
  const commentList = $derived(contribution ? (comments.data ?? []) : []);
  const notice = $derived(commentsNotice(contribution !== null, comments));
  // Today joins the feed once the window reaches it: no newer Pages are left to load.
  const feed = $derived(buildFeed(loaded, today, !pages.hasPreviousPage, commentList));
  const upcoming = $derived(upcomingCount(loaded, today));
  /** A window opened on a far date that does not (yet) include Today. */
  const away = $derived(anchor !== null && pageIndex(feed, today) < 0);
  /** Where the Journal opens: Today's Page. */
  const open = $derived(openIndex(feed, today));

  let list = $state<ReturnType<typeof VirtualList<FeedItem>> | null>(null);
  let scrolled = $state({ top: 0, height: 0 });
  /** The room the feed keeps after its last row (the composer fade plus one `--pad`), measured in px. 0 until mounted. */
  let feedEnd = $state(0);
  let opened = false;
  /** The opening scroll has landed, so the pills can trust the scroll position (not before). */
  let landed = $state(false);
  /** Resolves a `goToToday` that is waiting for the newest Pages. */
  let openedDone: (() => void) | null = null;
  /** A jump to a date outside the loaded window, waiting for the window that starts there. */
  let jump = $state.raw<{ date: string; entryId?: string; done: () => void } | null>(null);
  let calendarOpen = $state(false);
  let calendarAnchor = $state<HTMLButtonElement | null>(null);
  let calendarHighlight = $state(untrack(() => today));

  // Where Today's area starts: the pills and the opening scroll are measured from here. Row
  // measurements aren't reactive, so it is read again on every scroll, not just when the feed changes.
  const todayTop = $derived.by(() => {
    void feed;
    void scrolled;
    return list && open > 0 ? list.offsetOf(open) : 0;
  });
  /** Where Today's Page ends (the row after it starts); Infinity when it is the last row. */
  const todayEnd = $derived.by(() => {
    void feed;
    void scrolled;
    return list && open + 1 < feed.length ? list.offsetOf(open + 1) : Number.POSITIVE_INFINITY;
  });
  /** Where the first future Page starts; null when none is loaded. */
  const upcomingTop = $derived.by(() => {
    void feed;
    void scrolled;
    const at = upcomingIndex(feed, today);
    return list && at >= 0 ? list.offsetOf(at) : null;
  });
  /** Which way a far window lies from Today (the Today pill points back that way). */
  const awayDirection = $derived<Away>(away ? ((anchor ?? today) < today ? 'past' : 'future') : null);

  // Changes that arrive from another device (sync). The Rust event announces the change and the
  // refetch lands after it; `RemoteWatch` compares the loaded Pages before and after, so this
  // device's own writes (which send no such event) never follow or count.
  const remote = new RemoteWatch();
  /** Whether the view was at the end at the last scroll: read from before the data changes. */
  let atEnd = true;
  /** New Entries from another device not yet seen, oldest first. */
  let unseen = $state.raw<string[]>([]);
  const unseenIds = $derived(unseen.filter(hasEntry));
  let feedBox = $state<HTMLElement | null>(null);
  const pill = $derived(
    landed
      ? jumpPill(scrolled.top, scrolled.height, todayTop, todayEnd, upcomingTop, awayDirection, unseenIds.length)
      : null,
  );

  function onviewport(top: number, height: number) {
    scrolled = { top, height };
    atEnd = !list || isAtEnd(top, height, list.totalSize(), feedEnd);
    if (unseen.length > 0) markSeen();
  }

  /** The rendered row of an Entry, or null when it is not on screen. */
  function entryRow(id: string): HTMLElement | null {
    return document.querySelector<HTMLElement>(`[data-entry-id="${CSS.escape(id)}"]`);
  }

  /** Drops the unseen Entries that are now in view (or the whole lot when at the end). */
  function markSeen() {
    const box = feedBox?.getBoundingClientRect();
    const inView = (id: string) => {
      if (atEnd) return true;
      const r = entryRow(id)?.getBoundingClientRect();
      return !!box && !!r && r.top < box.bottom - feedEnd && r.bottom > box.top;
    };
    const left = unseenAfterScroll(unseen, inView, hasEntry);
    if (left.length !== unseen.length) unseen = left;
  }

  onMount(() => {
    let stop: (() => void) | undefined;
    let gone = false;
    void events.journalChangedEvent
      .listen(() => remote.announce(untrack(() => loaded), today, atEnd, Date.now()))
      .then((off) => (gone ? off() : (stop = off)));
    return () => {
      gone = true;
      stop?.();
    };
  });

  // The refetch after an announcement: follow the end, or count what is waiting below.
  $effect(() => {
    void pages.dataUpdatedAt;
    untrack(() => {
      const landing = remote.land(loaded, today, [nav.composingId, editing.arrived], Date.now(), pages.isFetching);
      if (!landing) return;
      if (landing.follow) void followEnd();
      else if (landing.arrived.length > 0) {
        unseen = [...unseen, ...landing.arrived];
        void clearVisibleUnseen();
      }
    });
  });

  /** Entries that arrive already in view never need the pill: check once their rows are rendered and measured. */
  async function clearVisibleUnseen() {
    await nextFrames(2);
    if (unseen.length > 0) markSeen();
  }

  /** Scrolls back to the end once the grown row is measured (a few frames, like the opening scroll). */
  async function followEnd() {
    let before = Number.NaN;
    for (let i = 0; i < OPEN_SETTLE_FRAMES; i++) {
      await nextFrames(1);
      if (!list) return;
      const total = list.totalSize();
      list.scrollToOffset(Math.max(0, total - scrolled.height));
      if (total === before) return;
      before = total;
    }
  }

  /** The "New entries" pill: the first of them at the top of the view (the rest follow); they count as seen. */
  function showNew() {
    const first = unseenIds[0];
    unseen = [];
    if (first) void revealEntry(first, 'start');
  }

  const estimate = (item: FeedItem) =>
    item.kind === 'month'
      ? MONTH_ESTIMATE_PX
      : PAGE_ESTIMATE_PX + item.page.entry_count * ENTRY_ESTIMATE_PX;

  function loadOlder() {
    if (pages.hasNextPage && !pages.isFetchingNextPage) void pages.fetchNextPage();
  }

  /** Newer Pages are appended below, once the window does not yet reach the newest. */
  function loadNewer() {
    if (pages.hasPreviousPage && !pages.isFetchingPreviousPage) void pages.fetchPreviousPage();
  }

  // A return visit keeps the feed where the shell restores it; asked now, before it is scrolled.
  const slot = usePageSlot();
  let landsFirst = landsOnOpen(
    slot.remembers('journal'),
    // J, N and the calendar keep the feed where it is; only Write and a reveal land.
    launcher.pending === 'write-today' || launcher.reveal !== null,
  );

  // Open with Today's header at the top of the view, once Today's place in the feed is known. Also
  // runs again after `goToToday` drops a far window, with `opened` cleared.
  $effect(() => {
    void anchor;
    if (opened || !list || feed.length === 0 || pages.isPlaceholderData || feedEnd === 0) return;
    const last = loaded.at(-1);
    if (last && last.date > today && pages.hasNextPage) {
      loadOlder(); // every loaded Page (even the oldest) is in the future: keep loading until Today is reached
      return;
    }
    opened = true;
    openedDone?.();
    openedDone = null;
    // Once the rows are rendered and the data is final, so nothing re-anchors over the scroll.
    const land = landsFirst;
    landsFirst = true; // a window re-opened by `goToToday` always lands
    void settle()
      .then(() => (land ? landOnToday() : undefined))
      .then(() => {
        landed = true;
        syncView();
      });
  });

  /** Reads the view as it is now into `scrolled`: a feed that fits makes no scroll event to do it. */
  function syncView() {
    if (!list) return;
    const { top, height } = list.viewport();
    if (top !== scrolled.top || height !== scrolled.height) onviewport(top, height);
  }
  // Rows arriving or resizing move Today without a scroll event: the pills read the live view.
  $effect(() => {
    void feed;
    void feedEnd;
    if (landed) untrack(() => void settle().then(syncView));
  });

  /**
   * Puts Today's header at the top. Rows are only estimated until they render and are measured, so
   * one jump can end off: a few px when rows above re-measure, or short when the rows below are not
   * measured yet and the list is too short to scroll that far. It is repeated until the view sits on
   * Today's offset and that offset stops changing (a few frames).
   */
  async function landOnToday() {
    slot.landed();
    let before = Number.NaN;
    for (let i = 0; i < OPEN_SETTLE_FRAMES; i++) {
      list?.scrollToIndex(open);
      await nextFrames(1);
      const at = list?.offsetOf(open) ?? 0;
      if (at === before && Math.abs(scrolled.top - at) < 1) return;
      before = at;
    }
  }

  /** Waits until a smooth scroll has stopped: the scroll position holds for two frames (or ~1s). */
  async function scrollSettled() {
    let before = Number.NaN;
    for (let i = 0, still = 0; i < SMOOTH_SETTLE_FRAMES && still < 2; i++) {
      await nextFrames(1);
      still = scrolled.top === before ? still + 1 : 0;
      before = scrolled.top;
    }
  }

  /**
   * Back to where the Journal opens, Today. Where Today is loaded it is a scroll (smooth for a
   * hop back); from a far window it drops that window for the newest Pages and resolves once
   * they are in and scrolled to.
   */
  async function goToToday(smooth = false) {
    if (!away) {
      // Far away the rows between are only estimated, and a smooth scroll over them stops short.
      // Jump to one screen short of Today first, let those rows measure, then glide the last screen.
      const { preJump } = smooth && !prefersReducedMotion()
        ? hopPlan(scrolled.top, scrolled.height, list?.offsetOf(open) ?? 0, FAR_HOP_SCREENS)
        : { preJump: null };
      if (preJump !== null) {
        list?.scrollToOffset(preJump);
        await nextFrames(2);
      }
      list?.scrollToIndex(open, smooth);
      // A hop lands on estimated heights; correct it once it stops.
      if (smooth) await scrollSettled();
      await landOnToday();
      return;
    }
    await new Promise<void>((done) => {
      list?.releaseAnchor(); // the cached newest window shares rows with this one; do not hold them
      openedDone = done;
      opened = false;
      anchor = null;
    });
  }

  // A search asked for from ⌘K (possibly just before this page mounted) opens with its words.
  $effect(() => {
    const query = searchLauncher.pending;
    if (query === null) return;
    searchLauncher.pending = null;
    search.openFor(query);
    // The palette gives focus back to where it was as it closes; take it again once it has.
    setTimeout(() => searchView?.focus(false), PALETTE_CLOSE_MS);
  });

  // While search is open or parked, Back (Android) belongs to it: return to the results, or leave.
  $effect(() => {
    if (!search.active && !search.parked) return;
    return interceptBack(() => {
      const leaving = search.active;
      search.back();
      if (leaving) focusComposerSoon();
    });
  });

  /** Loads the next batch of older Pages and waits until they are in the feed. */
  async function loadOlderNow() {
    if (!pages.hasNextPage || pages.isFetchingNextPage) return;
    await pages.fetchNextPage();
    await settle();
  }

  /** The Entry's row, jumping to its Page first when that is not rendered; null when it is not loaded. */
  async function rowOf(id: string): Promise<HTMLElement | null> {
    let row = entryRow(id);
    if (row) return row;
    const date = feedEntries(loaded).find((e) => e.id === id)?.date;
    const index = date ? pageIndex(feed, date) : -1;
    if (index < 0 || !list) return null;
    list.scrollToIndex(index);
    for (let i = 0; i < 30 && !row; i++) {
      await nextFrames(1);
      row = entryRow(id);
    }
    return row;
  }

  /**
   * Gives the Entry's row the keyboard focus and scrolls it into view (clear of the pinned header
   * and the composer fade, through the row's scroll margins). `align` 'start' puts the row at the top
   * of the view, just below the pinned header (`scroll-mt` on the row), so the Entries after it show
   * too; near the end the scroll clamps there. Default 'nearest' moves only as far as needed.
   */
  async function revealEntry(id: string, align: 'nearest' | 'start' = 'nearest') {
    const row = await rowOf(id);
    if (!row) return;
    row.focus({ preventScroll: true });
    row.scrollIntoView({ block: align });
  }

  function hasEntry(id: string) {
    return feedEntries(loaded).some((e) => e.id === id);
  }

  /**
   * Shows the Entry the composer just finished, moving the feed only as far as needed (not at all
   * when it is already in view). Waits for the refreshed Pages to bring it; an Entry written for a
   * date outside the loaded window goes through `scrollTo`, which restarts the feed there.
   */
  async function revealArrived(id: string, date: string | null) {
    for (let i = 0; i < 60 && !hasEntry(id); i++) {
      if (i >= 2 && !pages.isFetching && nav.composingId === null) break;
      await nextFrames(1);
    }
    if (!hasEntry(id)) {
      if (date) await scrollTo(date, id);
      return;
    }
    (await rowOf(id))?.scrollIntoView({ block: 'nearest' });
  }

  $effect(() => {
    const id = editing.arrived;
    if (id === null) return;
    untrack(() => void revealArrived(id, editing.arrivedDate));
  });

  /**
   * Shows the comment the composer just posted to `taskId`, as a finished line is shown: it is on
   * Today, so a window on a far date goes there first.
   */
  async function revealComment(taskId: string) {
    const { data } = await comments.refetch();
    await settle();
    const made = newestCommentOf(data ?? [], taskId);
    if (!made) return;
    if (pageIndex(feed, today) < 0) await scrollTo(today);
    const find = () => document.querySelector(`[data-comment-id="${CSS.escape(made.comment.id)}"]`);
    let row = find();
    const index = pageIndex(feed, today);
    if (!row && list && index >= 0) {
      list.scrollToIndex(index);
      for (let i = 0; i < 30 && !row; i++) {
        await nextFrames(1);
        row = find();
      }
    }
    // The box shrinks back as the comment lands: measure once that has happened.
    await nextFrames(2);
    find()?.scrollIntoView({ block: 'nearest' });
  }

  $effect(() => {
    const taskId = editing.commented;
    if (taskId === null) return;
    editing.commented = null;
    untrack(() => void revealComment(taskId));
  });

  function focusComposerSoon() {
    if (!viewport.isPhone) void tick().then(() => nav.focusComposer?.());
  }

  /** A launcher request taken once the page is up: J / N and ⌘K's New entry (focus the composer in place), the Home card's Write (lands on Today, 'write-today'), or ⌘K's Go to date. */
  async function takeRequest(request: JournalRequest) {
    if (request === 'go-to-date') {
      setTimeout(() => {
        if (!calendarOpen) openCalendar();
      }, PALETTE_CLOSE_MS);
      return;
    }
    // Search steps aside and an open edit is saved, so the composer is the one thing in front of you.
    if (search.active || search.parked) search.close();
    await editing.finisher?.();
    await tick();
    // Only a request from another page (Home's Write) lands on Today; J and N stay where you are.
    if (request === 'write-today') await goToToday();
    // The palette gives focus back as it closes; take it again once it has.
    setTimeout(() => nav.compose?.(), PALETTE_CLOSE_MS);
  }

  $effect(() => {
    const request = launcher.pending;
    if (request === null) return;
    launcher.pending = null;
    untrack(() => void takeRequest(request));
  });

  // A link (Activity's Open) names a Page and maybe an Entry: taken once the feed has loaded.
  $effect(() => {
    const target = launcher.reveal;
    if (target === null || !list || pages.isPending) return;
    launcher.reveal = null;
    untrack(() => void scrollTo(target.date, target.entry ?? undefined));
  });

  /** Opening a result: search steps aside (kept for Back), the feed scrolls to the Entry and flashes it. */
  async function openHit(hit: Hit, scrollTop: number) {
    search.park(scrollTop);
    await scrollTo(hit.page_date, hit.id);
  }

  function toggleSearch() {
    const wasActive = search.active;
    search.toggle();
    if (wasActive) focusComposerSoon();
  }

  /** Waits for what the feed does after a data change: Svelte's flush, then Query's notification. */
  async function settle() {
    await tick();
    await new Promise<void>((resolve) => setTimeout(resolve, 0));
  }

  async function nextFrames(n: number) {
    for (let i = 0; i < n; i++) await new Promise((resolve) => requestAnimationFrame(resolve));
  }

  /**
   * Scrolls to the Page for `date` and flashes its header, or the Entry `entryId` on it. A Page
   * outside the loaded window opens a new window starting AT that date, so only the Pages around
   * it load (not every Page in between). Gives up quietly when no Page has that date.
   */
  async function scrollTo(date: string, entryId?: string) {
    if (search.active) search.close(); // a calendar jump or a toast's Show leaves search
    await settle();
    if (pageIndex(feed, date) >= 0) return land(date, entryId);
    if (date === today) return goToToday();
    await new Promise<void>((done) => {
      jump = { date, entryId, done };
      anchor = date;
    });
  }

  // A jump waits for the window that starts at its date, then lands on it.
  $effect(() => {
    const target = jump;
    if (!target || !list || pages.isPlaceholderData) return;
    if (pageIndex(feed, target.date) < 0) {
      if (pages.isFetching) return;
      jump = null; // that date has no Page any more
      target.done();
      return;
    }
    jump = null;
    // Let the list take the new rows first, so the jump measures the window it lands in.
    untrack(() => void settle().then(() => land(target.date, target.entryId)).then(target.done));
  });

  /** Jumps to a loaded Page, flashes its header or the Entry on it. */
  async function land(date: string, entryId?: string) {
    slot.landed();
    const index = pageIndex(feed, date);
    if (index < 0 || !list) return;
    list.scrollToIndex(index);
    if (!entryId) {
      nav.flashPageFor(date);
      landFocus(date === today ? undefined : feedEntries(loaded).find((e) => e.date === date)?.id);
      return;
    }
    // The Entry's row renders once the jump lands; bring it to mid-screen, clear of the pinned header.
    for (let i = 0; i < 30; i++) {
      await nextFrames(1);
      const row = entryRow(entryId);
      if (row) {
        row.scrollIntoView({ block: 'center' });
        break;
      }
    }
    nav.flashEntryFor(entryId);
    landFocus(entryId);
  }

  /**
   * After a jump the keyboard is where the view is: on the Entry landed on (a search result, a
   * link), else the Page's first Entry, else (Today, or a Page with none) the composer. The ring only shows for a keyboard user
   * (`:focus-visible`), and a phone has no focus to place.
   */
  async function landFocus(entryId: string | undefined) {
    if (viewport.isPhone) return;
    if (entryId === undefined) return focusComposerSoon();
    focus.send({ type: 'focus', id: entryId });
    (await rowOf(entryId))?.focus({ preventScroll: true });
  }

  /** The Page at the bottom edge of the view (nearest the composer), for the keys that land on its newest Entry. */
  function dateInView(): string | null {
    if (!list) return null;
    const { top, height } = list.viewport(); // live: `scrolled` is only as fresh as the last scroll event
    return pageAt(feed, list.indexAt(top + Math.max(0, height - 1)));
  }

  function openCalendar() {
    const at = list ? list.indexAt(scrolled.top + 1) : 0;
    calendarHighlight = pageAt(feed, at) ?? today;
    calendarOpen = !calendarOpen;
  }

  function onkeydown(e: KeyboardEvent) {
    // ↑ or ↓ with nothing focused (after ⌥J, say) lands on the newest Entry on the Page in view.
    if (slot.active && !search.active && enteringList(e)) {
      e.preventDefault();
      void focus.fromView();
      return;
    }
    if (!hasMod(e) || e.shiftKey) return;
    if (e.code === 'KeyG' || e.key === 'g') {
      e.preventDefault();
      openCalendar();
    } else if (e.code === 'KeyF' || e.key === 'f') {
      e.preventDefault(); // not the browser's find
      if (search.active) searchView?.focus();
      else search.open();
    }
  }
</script>

<svelte:window {onkeydown} />

{#snippet headerActions()}
  <IconButton
    icon={Search}
    label="Search Journal"
    shortcut={shortcutLabel('F')}
    aria-pressed={search.active}
    onclick={toggleSearch}
  />
  <IconButton
    bind:ref={calendarAnchor}
    icon={CalendarDays}
    label="Go to date"
    shortcut={shortcutLabel('G')}
    aria-haspopup="dialog"
    aria-expanded={calendarOpen}
    onclick={openCalendar}
  />
{/snippet}

<div class="flex h-full">
<div class="flex h-full min-w-0 flex-1 flex-col">
  <!-- Phone shows a large title here; on desktop PageHeader renders nothing and the box collapses. -->
  <div class="shrink-0 px-(--pad) pt-(--pad) empty:hidden">
    <PageHeader title="Journal" actions={headerActions} moduleActions />
  </div>
  <!-- --feed-fade is the composer fade's height; the feed keeps that plus one --pad after its last row. -->
  <div class="relative min-h-0 flex-1 [--feed-fade:1.5rem]">
    <div
      aria-hidden="true"
      class="pointer-events-none invisible absolute h-[calc(var(--feed-fade)+var(--pad))] w-0"
      bind:clientHeight={feedEnd}
    ></div>
    {#if notice}
      <div class="absolute inset-x-0 top-0 z-10 page-column px-(--pad) pt-2">
        <ErrorBanner message={notice} error={comments.error} onretry={() => comments.refetch()} />
      </div>
    {/if}
    <div class="h-full" inert={search.active} bind:this={feedBox}>
    {#if pages.isPending}
      <div class="page-column flex flex-col gap-3 px-(--pad) py-4">
        <Skeleton class="h-6 w-48" />
        <Skeleton class="h-16 w-full" />
      </div>
    {:else if pages.isError}
      <div class="page-column px-(--pad) py-4">
        <ErrorBanner
          message="The Journal couldn't load."
          error={pages.error}
          onretry={() => pages.refetch()} />
      </div>
    {:else if feed.length === 0}
      <div class="page-column px-(--pad)">
        <EmptyState
          icon={NotebookPen}
          hue="--hue-journal"
          title="A blank page"
          description="Your first Entry starts here. Write a line, or a lot."
        >
          {#snippet action()}
            <span class="text-xs text-faint">Start typing in the box below</span>
          {/snippet}
        </EmptyState>
      </div>
    {:else}
      <VirtualList
        bind:this={list}
        scrollKey="journal"
        items={feed}
        getKey={(item) => item.key}
        estimateSize={estimate}
        onnearstart={loadOlder}
        onnearend={loadNewer}
        {onviewport}
        isSticky={(item) => item.kind === 'page'}
        class="h-full px-(--pad)"
        columnClass="page-column"
        paddingEnd={feedEnd}
      >
        {#snippet pinned(item)}
          {#if item.kind === 'page'}<PageHeading page={item.page} {today} summary={prefs.pageSummary} />{/if}
        {/snippet}
        {#snippet row(item)}
          {#if item.kind === 'month'}
            <GroupLabel>{item.label}</GroupLabel>
          {:else}
            <PageSection
              page={item.page}
              comments={item.comments}
              {today}
              {timeFormat}
              summary={prefs.pageSummary} />
          {/if}
        {/snippet}
      </VirtualList>
      <!-- The feed fades out above the composer instead of ending on a hard edge. -->
      <div
        class="pointer-events-none absolute inset-x-0 bottom-0 h-(--feed-fade) bg-linear-to-t from-bg to-transparent"
      ></div>
    {/if}
    </div>
    {#if search.active}
      <SearchView
        bind:this={searchView}
        {search}
        {today}
        weekStart={core.weekStart}
        {timeFormat}
        onopen={openHit}
        onclose={focusComposerSoon}
        class="absolute inset-0 z-20"
      />
    {/if}
    {#if !search.active && (pill || search.parked)}
      <!-- Every floating pill, in the right corner: see PageRail. The overlay never takes clicks. -->
      <PageRail pageWidth={core.pageWidth}>
            {#if pill?.edge === 'top'}
              <!-- Below the pinned Page header, so the pill never hides the date. -->
              <Pill class="pointer-events-auto mt-[4.25rem]" icon={ArrowUp} onclick={() => void goToToday(true)}>
                Today
              </Pill>
            {/if}
            <!-- Just above the fade over the composer; "Back to results" is the lowest, a jump pill stacks above it. -->
            <div class="mt-auto mb-8 flex flex-col items-[inherit] gap-2">
              {#if pill?.edge === 'bottom' && pill.target === 'upcoming'}
                <Pill
                  class="pointer-events-auto"
                  tone="tinted"
                  hue="--hue-journal"
                  icon={ArrowDown}
                  onclick={() => list?.scrollToIndex(upcomingIndex(feed, today), true)}
                >
                  Upcoming ({upcoming})
                </Pill>
              {:else if pill?.edge === 'bottom' && pill.target === 'new'}
                <Pill
                  class="pointer-events-auto"
                  tone="tinted"
                  hue="--hue-journal"
                  icon={ArrowDown}
                  onclick={showNew}
                >
                  New entries ({unseenIds.length})
                </Pill>
              {:else if pill?.edge === 'bottom'}
                <Pill class="pointer-events-auto" icon={ArrowDown} onclick={() => void goToToday(true)}>
                  Today
                </Pill>
              {/if}
              {#if search.parked}
                <Pill
                  class="pointer-events-auto"
                  tone="tinted"
                  hue="--hue-journal"
                  icon={ArrowLeft}
                  onclick={() => search.open()}
                  ondismiss={() => search.close()}
                  dismissLabel="Dismiss search results"
                >
                  Back to results
                </Pill>
              {/if}
            </div>
      </PageRail>
    {/if}
  </div>
  <ComposerDock class={search.active ? 'hidden' : ''} />
  <JournalDeleteFollower />
  <KeyboardBar
    visible={viewport.isPhone && keyboard.open && editing.active !== null}
    onaction={(command) => editing.active?.run(command)}
  />
</div>
{#if nav.historyEntry}
  <ItemHistoryPanel
    item={{ module: 'journal', entity: 'entry', id: nav.historyEntry }}
    {timeFormat}
    onclose={() => (nav.historyEntry = null)}
    onresolve={resolveConflict}
    onseeactivity={(item, title) => {
      requestActivityItem(item, title);
      nav.historyEntry = null;
      moduleContext.navigate(ACTIVITY_PATH);
    }}
    onopen={(row) => {
      if (row.date) void nav.scrollTo?.(row.date, row.item.id);
      if (viewport.isPhone) nav.historyEntry = null;
    }}
  />
{/if}
</div>
<UnsavedEntryDialog />
<JournalCalendar
  bind:open={calendarOpen}
  anchor={calendarAnchor}
  {today}
  weekStart={core.weekStart}
  highlight={calendarHighlight}
  onshow={(date) => void scrollTo(date)}
  onwrite={(date) => nav.writeOn(date)}
/>
