<!--
  TodoPage: Todo's single route. The view (Inbox, Today, Upcoming, All, Done or a List) is held in
  Todo's own state, set from the desktop bar (or the phone's segments); this shows the one that is current. Search (the top
  bar's button, ⌘F, or ⌘K) lays its results over the view, which stays mounted underneath. The open
  Task's sheet (`?task=‹id›`) and the "steps still open" question live here too, and so does the
  desktop key map: every key goes through the one reducer in task-keymap.ts, which says what it
  means for the Task with the focus ring or the open sheet's Task (never the one under the pointer); the
  keys stay out of text fields, menus and Dialogs. Tasks are dragged by their rows (see
  drag.svelte.ts); the layer that floats above the page while one is held lives here.
  On the desktop the bar under the title (`TodoBar`: the segments and the "Lists ▾" menu) sits above
  the scroller, so it stays put and can take a dragged Task from anywhere in a long view; a
  horizontal wheel swipe (trackpad, Magic Mouse, Shift+scroll) over the page walks the views in the
  bar's order, Lists last, stopping at both ends (the sidebar's wheel changes Module instead).
  On a phone this is also where the chrome lives: the segments pinned under the large title, the
  Lists sheet behind ☰, the swipe that walks Today, Upcoming, Inbox, All, Done and then each List
  (from the title, the segment bar, a group header or empty space; rows keep their own sideways
  swipes), the teal + button, and scrolling to the top when the
  Todo tab is tapped again.
-->
<script lang="ts">
  import { onDestroy, untrack } from 'svelte';
  import Plus from '~icons/lucide/plus';
  import type { Task } from '../../lib/ipc/bindings';
  import { lightTick } from '../../lib/haptic';
  import { keyboard } from '../../lib/keyboard.svelte';
  import { viewSwipeStep } from '../../lib/swipe';
  import { ROW_LIFTED } from './row-touch.svelte';
  import { wheelNav } from '../../lib/wheel-nav';
  import { addDays } from '../../lib/ui/calendar';
  import { phoneFab } from '../../lib/ui/sheet-open.svelte';
  import { pageHeader } from '../../lib/ui/page-header.svelte';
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
  import OpenStepsDialog from './OpenStepsDialog.svelte';
  import PhoneSegments from './PhoneSegments.svelte';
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
  import { addPlaceFor, smartView, swipedView } from './views';

  // The shared clock ticks only while someone is subscribed; the views read the day and the minute
  // from it, so midnight rolls them over without any polling of ours.
  onDestroy(clock.subscribe());
  followCoreSettings();

  // A slide left from an earlier swipe must not replay when the page mounts again (the route slides then).
  todoNav.slide = null;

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

  let searchView = $state<ReturnType<typeof TodoSearch> | null>(null);

  // --- Phone chrome ----------------------------------------------------------------------------
  let listsOpen = $state(false);
  let scroller = $state<HTMLElement | null>(null);

  // The segments sit under each page's large title, so the title row asks for them (see PageHeader).
  $effect(() => {
    if (!viewport.isPhone || todoSearch.active) return;
    return pageHeader.setPhoneBar(segments);
  });

  // Toasts keep clear of the + button while it shows.
  $effect(() => {
    phoneFab.shown = viewport.isPhone && !todoSearch.active && !keyboard.open;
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
    untrack(() => scroller?.scrollTo({ top: 0, behavior: reduce ? 'auto' : 'smooth' }));
  });

  /** Where a sideways swipe on the title, segment bar, group header, a Task row or empty space began. */
  let swipeFrom: { x: number; y: number; id: number } | null = null;
  /** Controls inside a row keep their own touches: a swipe never starts on them. */
  const ROW_CONTROLS = 'button, a, input, textarea, select, [role="checkbox"], [data-no-drag]';
  /** Empty space: the scroller's own padding, the slide wrapper and a page's column. */
  const emptySpace = (t: Element) => t === scroller || t.matches('[data-view-slide], .page-column');
  const swipeStart = (e: PointerEvent) => {
    swipeFrom = null;
    if (e.pointerType === 'mouse' || !viewport.isPhone) return;
    const target = e.target as Element;
    if (target.closest('[data-no-view-swipe]')) return;
    const inRow = target.closest('[data-task-row]') !== null;
    if (inRow && target.closest(ROW_CONTROLS)) return;
    if (inRow || target.closest('[data-view-swipe]') || emptySpace(target)) {
      swipeFrom = { x: e.clientX, y: e.clientY, id: e.pointerId };
    }
  };
  // A held Task row lifted: this touch is a menu or a drag now, not a view swipe.
  $effect(() => {
    const el = scroller;
    if (!el) return;
    const forget = () => (swipeFrom = null);
    el.addEventListener(ROW_LIFTED, forget);
    return () => el.removeEventListener(ROW_LIFTED, forget);
  });
  const swipeEnd = (e: PointerEvent) => {
    const from = swipeFrom;
    swipeFrom = null;
    if (!from || from.id !== e.pointerId) return;
    const step = viewSwipeStep(e.clientX - from.x, e.clientY - from.y);
    if (step === 0) return;
    const listIds = (sidebar.data?.lists ?? []).map((l) => l.list.id);
    const next = swipedView(todoNav.view, step, listIds);
    if (!next) return;
    lightTick();
    todoNav.swipeTo(next, step);
  };

  /** A wheel swipe over the page: one view along the Mac's walk, sliding in from that side. */
  function wheelStep(step: -1 | 1) {
    const listIds = (sidebar.data?.lists ?? []).map((l) => l.list.id);
    const next = swipedView(todoNav.view, step, listIds, 'desktop');
    if (next) todoNav.swipeTo(next, step);
  }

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

<svelte:window {onkeydown} {onkeyup} {onfocusin} {onpointerdown} />

{#snippet segments()}
  <PhoneSegments onmore={() => (listsOpen = true)} moreOpen={listsOpen} />
{/snippet}

<div
  class="relative flex h-full flex-col"
  use:wheelNav={{ area: 'todo', onstep: wheelStep, enabled: () => !viewport.isPhone && !todoSearch.active }}
>
  {#if !viewport.isPhone}
    <div class="shrink-0 px-(--pad) pt-(--page-top)" inert={todoSearch.active}>
      <div class="page-column"><TodoBar /></div>
    </div>
  {/if}
  <div
    bind:this={scroller}
    data-task-scope="view"
    data-wheel-pass
    class="selectable min-h-0 flex-1 overflow-y-auto px-(--pad) pb-(--pad) phone:pt-(--page-top) phone:pb-24 phone:[scrollbar-width:none]"
    inert={todoSearch.active}
    aria-hidden={todoSearch.active}
    style:touch-action="pan-y"
    onpointerdown={swipeStart}
    onpointerup={swipeEnd}
    onpointercancel={() => (swipeFrom = null)}
  >
    {#key `${view.kind}:${view.id}`}
      <div data-view-slide class={todoNav.slide === 'next' ? 'view-slide-next' : todoNav.slide === 'prev' ? 'view-slide-prev' : ''}>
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
      </div>
    {/key}
  </div>
  {#if todoSearch.active}
    <div class="absolute inset-0 z-10">
      <TodoSearch bind:this={searchView} />
    </div>
  {:else if viewport.isPhone && !keyboard.open}
    <button
      type="button"
      aria-label="New task"
      onclick={addHere}
      class="absolute right-4 bottom-4 z-20 grid size-14 cursor-pointer place-items-center rounded-lg bg-hue-todo text-on-accent
        shadow-[0_8px_22px_-6px_color-mix(in_oklch,var(--hue-todo)_60%,transparent)] transition-transform duration-(--dur) ease-out active:scale-[0.94]"
    >
      <Plus class="size-6" />
    </button>
  {/if}
</div>

<ListsSheet bind:open={listsOpen} />

{#if taskSheet.id !== null}
  <TaskSheet id={taskSheet.id} />
{/if}
<OpenStepsDialog />
<DragLayer kind="task" />
