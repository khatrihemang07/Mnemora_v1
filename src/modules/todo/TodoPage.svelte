<!--
  TodoPage: Todo's single route. The view (Inbox, Today, Upcoming, All, Done or a List) is held in
  Todo's own state, set from the desktop bar (or the phone's View bar); this shows the one that is current. Search (the top
  bar's button, ⌘F, or ⌘K) lays its results over the view, which stays mounted underneath. The open
  Task's sheet (`?task=‹id›`) and the "steps still open" question live here too, and so does the
  desktop key map: every key goes through the one reducer in task-keymap.ts, which says what it
  means for the Task with the focus ring or the open sheet's Task (never the one under the pointer); the
  keys stay out of text fields, menus and Dialogs. Tasks are dragged by their rows (see
  drag.svelte.ts); the layer that floats above the page while one is held lives here.
  On the desktop the bar under the title (`TodoBar`: the segments and the "Lists ▾" menu) sits above
  the scroller, so it stays put and can take a dragged Task from anywhere in a long view. A
  vertical wheel only scrolls; a horizontal two-finger trackpad swipe anywhere on the page moves one
  view along Inbox, Today, Upcoming, All, Done (`lib/trackpad-swipe.ts`, `macNeighbour`), once per swipe.
  On a phone this is also where the chrome lives: the View bar (`ViewBar`) at the bottom, just above
  the tab bar (hidden while the keyboard is up or search is open), the Lists sheet behind its ☰, the
  teal + button above it, and scrolling to the top when the Todo tab is tapped again. A sideways
  swipe on the page changes Module (the pager); on the View bar it changes view.
-->
<script lang="ts">
  import { onDestroy, untrack } from 'svelte';
  import Plus from '~icons/lucide/plus';
  import type { Task } from '../../lib/ipc/bindings';
  import { keyboard } from '../../lib/keyboard.svelte';
  import { addDays } from '../../lib/ui/calendar';
  import { phoneFab, phoneViewBar } from '../../lib/ui/sheet-open.svelte';
  import { interceptBack, usePageSlot } from '../../lib/router';
  import { scrollsSideways } from '../../lib/pager-guard';
  import { isMobileOs } from '../../lib/platform';
  import { viewport } from '../../lib/viewport.svelte';
  import { clock } from '../../lib/time/clock.svelte';
  import { createQuery } from '@tanstack/svelte-query';
  import AllPage from './AllPage.svelte';
  import { todoClock } from './clock.svelte';
  import DonePage from './DonePage.svelte';
  import DragLayer from './DragLayer.svelte';
  import { drag } from './drag.svelte';
  import InboxPage from './InboxPage.svelte';
  import ListPage from './ListPage.svelte';
  import ListsSheet from './ListsSheet.svelte';
  import { todoNav } from './nav.svelte';
  import DeleteTreeDialog from './DeleteTreeDialog.svelte';
  import OpenStepsDialog from './OpenStepsDialog.svelte';
  import { followCoreSettings } from './prefs.svelte';
  import { listsQuery } from './queries';
  import { quickAdd } from './quick-add.svelte';
  import { quickEditing } from './quick-edit.svelte';
  import { todoSearch } from './search.svelte';
  import {
    dateTaskToday,
    deleteTaskWithUndo,
    setTaskPriority,
    tickTask,
    untickTask,
    wontDoTask,
  } from './task-actions';
  import { taskFocus } from './task-focus.svelte';
  import { inSheetScope, isTyping, overlayOpen, taskRows } from './task-keys.svelte';
  import { IDLE_KEYS, type KeyAction, type KeyScene, reduceKey } from './task-keymap';
  import TaskSheet from './TaskSheet.svelte';
  import { taskSheet } from './task-sheet.svelte';
  import TodayPage from './TodayPage.svelte';
  import TodoBar from './TodoBar.svelte';
  import TodoSearch from './TodoSearch.svelte';
  import UpcomingPage from './UpcomingPage.svelte';
  import { createTrackpadSwipe } from '../../lib/trackpad-swipe';
  import ViewBar from './ViewBar.svelte';
  import { macNeighbour } from './view-walk';
  import { addPlaceFor, smartView } from './views';

  // The shared clock ticks only while someone is subscribed; the views read the day and the minute
  // from it, so midnight rolls them over without any polling of ours.
  onDestroy(clock.subscribe());
  followCoreSettings();
  const slot = usePageSlot();

  const view = $derived(todoNav.view);

  // What the drag labels need: today and the Lists by id.
  const sidebar = createQuery(() => listsQuery());
  $effect(() => {
    drag.context = {
      today: todoClock.today,
      lists: new Map((sidebar.data?.lists ?? []).map((e) => [e.list.id, e.list])),
    };
  });

  // Search belongs to the view it was opened on: picking another one (or leaving Todo) ends it.
  $effect(() => {
    void todoNav.view;
    untrack(() => todoSearch.close());
  });
  onDestroy(() => {
    todoSearch.close();
    taskFocus.id = null;
  });

  // A page opened from another (a Task sheet's List link) goes back to it: Android Back, ⌘[ and the
  // mouse's back button do what the header's ← does. Overlays that open later take Back first.
  $effect(() => {
    if (!slot.active || todoNav.origin === null) return;
    return interceptBack(() => void todoNav.back());
  });

  // --- Mac trackpad ----------------------------------------------------------------------------
  let root = $state<HTMLElement | null>(null);
  const swipe = createTrackpadSwipe();

  // A two-finger sideways swipe moves one view (fingers left: the next view to the right, whatever
  // the scroll-direction setting). Not passive: a swipe we take must not also scroll or navigate the
  // WebView. Left alone: over sideways-scrolling content, text fields, anything open, or no neighbour.
  $effect(() => {
    if (!root || isMobileOs) return;
    const page = root;
    const onwheel = (e: WheelEvent) => {
      const step = swipe.feed({
        deltaX: e.deltaX,
        deltaY: e.deltaY,
        shiftKey: e.shiftKey,
        natural: (e as WheelEvent & { webkitDirectionInvertedFromDevice?: boolean })
          .webkitDirectionInvertedFromDevice,
        t: e.timeStamp,
      });
      if (e.shiftKey || Math.abs(e.deltaX) <= Math.abs(e.deltaY)) return;
      if (!slot.active || todoSearch.active || taskSheet.id !== null || overlayOpen(false)) return;
      if (quickEditing.id !== null || document.querySelector('[data-capture-box]')) return;
      if (isTyping(e.target) || isTyping(document.activeElement)) return;
      if (e.target instanceof Element && (e.target.closest('[data-no-pager]') || scrollsSideways(e.target, page))) return;
      if (step === 0) return;
      const next = macNeighbour(todoNav.view, step);
      if (!next) return;
      e.preventDefault();
      todoNav.go(next);
    };
    page.addEventListener('wheel', onwheel, { passive: false });
    return () => page.removeEventListener('wheel', onwheel);
  });

  let searchView = $state<ReturnType<typeof TodoSearch> | null>(null);

  // --- Phone chrome ----------------------------------------------------------------------------
  let listsOpen = $state(false);
  let scroller = $state<HTMLElement | null>(null);

  /** The View bar shows on a phone, except while search or the keyboard has the screen (as the tab bar). */
  const viewBarShown = $derived(viewport.isPhone && !todoSearch.active && !keyboard.open);

  // Toasts keep clear of the View bar and the + button while they show.
  $effect(() => {
    phoneViewBar.shown = slot.active && viewBarShown;
    return () => {
      phoneViewBar.shown = false;
    };
  });
  $effect(() => {
    phoneFab.shown = slot.active && viewport.isPhone && !todoSearch.active && !keyboard.open && !quickAdd.floating;
    return () => {
      phoneFab.shown = false;
    };
  });

  // The Todo tab tapped again: back to the top (Today was already chosen by `todoNav.home`).
  let seenTopRequests = todoNav.topRequests;
  $effect(() => {
    const asked = todoNav.topRequests;
    if (asked === seenTopRequests) return;
    seenTopRequests = asked;
    const reduce =
      document.documentElement.dataset.reduceMotion === 'true' ||
      window.matchMedia('(prefers-reduced-motion: reduce)').matches;
    slot.landed();
    untrack(() => scroller?.scrollTo({ top: 0, behavior: reduce ? 'auto' : 'smooth' }));
  });

  /** The + button: the capture box in a bottom sheet, for the place this view stands for. */
  function addHere() {
    const today = todoClock.today;
    const place = addPlaceFor(todoNav.view, today, addDays(today, 1));
    quickAdd.openFloating(place.date, place.listId);
  }

  let keys = IDLE_KEYS;

  /** The Task a key means: the one with the focus ring or focus, else none. */
  function keyTarget(e: KeyboardEvent): { task: Task | null; reach: KeyScene['target'] } {
    // The sheet's own Task, unless focus is in a picker or Dialog opened over it.
    if (taskSheet.id !== null) return { task: taskSheet.task, reach: 'ring' };
    const el = e.target instanceof Element ? e.target : null;
    const fromFocus = taskRows.get(el?.closest<HTMLElement>('[data-task-row]')?.dataset.taskRow);
    if (fromFocus) return { task: fromFocus, reach: 'ring' };
    // The ring counts while focus is on the page itself, not in the sidebar or a field.
    if (!el || el === document.body || el.closest('[data-task-scope]')) {
      const ringed = taskRows.get(taskFocus.id);
      if (ringed) return { task: ringed, reach: 'ring' };
    }
    // A row the pointer rests on is not a target (ADR 0013).
    return { task: null, reach: 'none' };
  }

  function sceneFor(e: KeyboardEvent): { scene: KeyScene; task: Task | null } {
    const sheetOpen = taskSheet.id !== null;
    const { task, reach } = keyTarget(e);
    const el = e.target instanceof Element ? e.target : null;
    return {
      task,
      scene: {
        typing: isTyping(e.target),
        overlay: sheetOpen ? !inSheetScope(e.target) || overlayOpen(true) : overlayOpen(false),
        sheet: sheetOpen,
        target: reach,
        taskOpen: task?.state === 'open',
        onControl: el?.closest('button, a, [role="checkbox"], summary') != null,
      },
    };
  }

  function onkeydown(e: KeyboardEvent) {
    if (e.metaKey && e.key === '[' && !isTyping(e.target) && canStepBack() && todoNav.back()) {
      e.preventDefault();
      return;
    }
    const { scene, task } = sceneFor(e);
    const result = reduceKey(keys, e, scene, Date.now());
    keys = result.state;
    if (!result.action) return;
    e.preventDefault();
    perform(result.action, task);
  }

  /** Runs what the key map decided. The sheet's own keys (⌘↑ ⌘↓ ⌘↵) are handled by the sheet. */
  function perform(action: KeyAction, task: Task | null) {
    switch (action.type) {
      case 'ring':
        taskFocus.move(action.dir);
        return;
      case 'clear-ring':
        taskFocus.clear();
        if (todoSearch.active) searchView?.focus(false);
        return;
      case 'search':
        if (todoSearch.active) searchView?.focus();
        else todoSearch.open();
        return;
      case 'go':
        todoSearch.close();
        todoNav.go(smartView(action.to));
        return;
      case 'sheet-step':
      case 'sheet-close':
        return;
    }
    if (!task) return;
    const next = taskFocus.id === task.id ? taskFocus.neighbour(task.id) : null;
    const settle = () => taskFocus.id === task.id && taskFocus.keepAfter(task.id, next);
    switch (action.type) {
      case 'complete':
        void (task.state === 'open' ? tickTask(task) : untickTask(task)).then(settle);
        break;
      case 'wont':
        void wontDoTask(task).then(settle);
        break;
      case 'open':
        taskSheet.open(task.id);
        break;
      case 'quick-edit':
        quickEditing.start(task.id);
        break;
      case 'when':
        taskRows.pickers(task.id)?.when();
        break;
      case 'today':
        void dateTaskToday(task).then(settle);
        break;
      case 'move-list':
        taskRows.pickers(task.id)?.moveToList();
        break;
      case 'priority':
        void setTaskPriority(task, action.value);
        break;
      case 'reorder':
        drag.keyboardMove(task, action.dir);
        break;
      case 'delete':
        void deleteTaskWithUndo(task).then((ok) => ok && settle());
        break;
    }
  }

  /** ← by ⌘[ or the mouse: only on the bare page, so the top sheet, menu or Dialog gets its own Back. */
  function canStepBack(): boolean {
    return slot.active && taskSheet.id === null && !overlayOpen(false);
  }

  /**
   * The mouse's back button (button 3): the same step back as ←. While a page was opened from
   * another it never reaches the WebView's own history, even when an overlay is up and swallows it.
   */
  function onmouseback(e: MouseEvent) {
    if (e.button !== 3 || !slot.active || todoNav.origin === null) return;
    e.preventDefault();
    if (canStepBack()) todoNav.back();
  }

  // A button takes Space on key-up: keep ⇧Space from also pressing the focused diamond.
  const onkeyup = (e: KeyboardEvent) =>
    e.key === ' ' && e.shiftKey && !isTyping(e.target) && keyTarget(e).task !== null && e.preventDefault();

  // The ring belongs to the page: focus moving to a field, the sidebar or a Dialog, or a click
  // anywhere but a row, drops it.
  const onfocusin = (e: FocusEvent) => {
    const el = e.target instanceof Element ? e.target : null;
    if (el && el !== document.body && !el.closest('[data-task-row], [data-task-scope]')) {
      taskFocus.id = null;
    }
  };
  const onpointerdown = (e: PointerEvent) => {
    if (!(e.target as Element | null)?.closest?.('[data-task-row]')) taskFocus.id = null;
  };
</script>

<svelte:window {onkeydown} {onkeyup} {onfocusin} {onpointerdown} onmouseup={onmouseback} onauxclick={(e) => e.button === 3 && slot.active && todoNav.origin !== null && e.preventDefault()} />

<div bind:this={root} class="relative flex h-full flex-col">
  {#if !viewport.isPhone}
    <div class="shrink-0 px-(--pad) pt-(--page-top)" inert={todoSearch.active}>
      <div class="page-column"><TodoBar /></div>
    </div>
  {/if}
  <div
    bind:this={scroller}
    data-task-scope="view"
    data-page-scroller="todo:{view.kind}:{view.id}"
    class="selectable min-h-0 flex-1 overflow-y-auto px-(--pad) pb-(--pad) phone:pt-(--page-top) phone:pb-24 phone:[scrollbar-width:none]"
    inert={todoSearch.active}
    aria-hidden={todoSearch.active}
    style:touch-action="pan-y"
  >
    {#key `${view.kind}:${view.id}`}
      {#if view.kind === 'list'}
        <ListPage id={view.id} />
      {:else if view.id === 'inbox'}
        <InboxPage />
      {:else if view.id === 'all'}
        <AllPage />
      {:else if view.id === 'today'}
        <TodayPage />
      {:else if view.id === 'upcoming'}
        <UpcomingPage />
      {:else}
        <DonePage />
      {/if}
    {/key}
  </div>
  {#if todoSearch.active}
    <div class="absolute inset-0 z-10">
      <TodoSearch bind:this={searchView} />
    </div>
  {:else if viewport.isPhone && !keyboard.open && !quickAdd.floating}
    <button
      type="button"
      aria-label="New task"
      onclick={addHere}
      class="absolute right-4 bottom-[4.5rem] z-20 grid size-14 cursor-pointer place-items-center rounded-lg bg-hue-todo text-on-accent
        shadow-[0_8px_22px_-6px_color-mix(in_oklch,var(--hue-todo)_60%,transparent)] transition-transform duration-(--dur) ease-out active:scale-[0.94]"
    >
      <Plus class="size-6" />
    </button>
  {/if}
  {#if viewBarShown}
    <ViewBar onmore={() => (listsOpen = true)} moreOpen={listsOpen} />
  {/if}
</div>

<ListsSheet bind:open={listsOpen} />

{#if taskSheet.id !== null}
  <TaskSheet id={taskSheet.id} />
{/if}
<OpenStepsDialog />
<DeleteTreeDialog />
<DragLayer kind="task" />
