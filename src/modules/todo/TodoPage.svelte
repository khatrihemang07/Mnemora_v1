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
  vertical wheel only scrolls; a horizontal two-finger trackpad stroke anywhere on the page moves one
  view along Inbox, Today, Upcoming, All, Done (`lib/stroke-pager.ts`, `macNeighbour`): one view per stroke.
  On a phone this is also where the chrome lives: the View bar (`ViewBar`) at the bottom, just above
  the tab bar (hidden while the keyboard is up or search is open), the Lists sheet behind its ☰, the
  teal + button above it, and scrolling to the top when the Todo tab is tapped again.
  A sideways swipe on the phone's View bar (only there; a drag on the list is the Module pager)
  moves between views like the Module pager moves between Modules (`lib/swipe-surface.ts`): finger
  left is the next view, the list follows the finger with the neighbouring view's real page beside
  it (Inbox, Today, Upcoming; past Upcoming the Lists sheet opens), a fifth of the width or a flick
  commits, and the View bar's pill travels with it. It rubber-bands left of Inbox and right of All,
  Done and a List.
-->
<script lang="ts">
  import { flushSync, onDestroy, untrack } from 'svelte';
  import Plus from '~icons/lucide/plus';
  import type { Task } from '../../lib/ipc/bindings';
  import { keyboard } from '../../lib/keyboard.svelte';
  import { addDays } from '../../lib/ui/calendar';
  import { phoneFab, phoneViewBar } from '../../lib/ui/sheet-open.svelte';
  import { interceptBack, usePageSlot } from '../../lib/router';
  import { isMobileOs } from '../../lib/platform';
  import { type SwipeProgress, swipeSurface } from '../../lib/swipe-surface';
  import { defaultWheelBlocked, strokePager } from '../../lib/stroke-pager';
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
    dateTaskSmart,
    deleteTaskWithUndo,
    setTaskPriority,
    tickTask,
    toggleCollapsed,
    untickTask,
    wontDoTask,
  } from './task-actions';
  import { taskFocus } from './task-focus.svelte';
  import { inSheetScope, isTyping, overlayOpen, taskRows } from './task-keys.svelte';
  import { IDLE_KEYS, type KeyAction, type KeyScene, reduceKey, treeStep } from './task-keymap';
  import TaskSheet from './TaskSheet.svelte';
  import { taskSheet } from './task-sheet.svelte';
  import TodayPage from './TodayPage.svelte';
  import TodoBar from './TodoBar.svelte';
  import TodoSearch from './TodoSearch.svelte';
  import UpcomingPage from './UpcomingPage.svelte';
  import ViewBar from './ViewBar.svelte';
  import { macNeighbour, phoneSwipe } from './view-walk';
  import { addPlaceFor, smartView, type TodoView } from './views';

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
  // A two-finger sideways stroke moves ONE view: the list follows the first px and, once the stroke
  // has travelled `STROKE_COMMIT_PX`, slides to the neighbouring view (fingers left: the next view to the right,
  // whatever the scroll-direction setting). Left alone: over sideways-scrolling content, text
  // fields, anything open, or while the page is not the active one (`strokePager`, `lib/stroke-pager.ts`).
  const tabStroke = strokePager({
    surface: () => track,
    neighbours: () => ({
      prev: macNeighbour(todoNav.view, -1) !== null,
      next: macNeighbour(todoNav.view, 1) !== null,
    }),
    onstep: (step) => {
      const next = macNeighbour(todoNav.view, step);
      if (next) todoNav.go(next);
    },
    blocked: (e, page) =>
      !slot.active ||
      todoSearch.active ||
      taskSheet.id !== null ||
      overlayOpen(false) ||
      quickEditing.id !== null ||
      document.querySelector('[data-capture-box]') !== null ||
      isTyping(e.target) ||
      isTyping(document.activeElement) ||
      defaultWheelBlocked(e, page),
  });

  let searchView = $state<ReturnType<typeof TodoSearch> | null>(null);

  // --- Phone chrome ----------------------------------------------------------------------------
  let listsOpen = $state(false);
  /** The moving track: the current view's page and, during a swipe, its neighbours beside it. */
  let track = $state<HTMLElement | null>(null);
  /** The current view's own scroller. */
  const currentScroller = () => track?.querySelector<HTMLElement>('[data-task-scope="view"]') ?? null;

  // --- Phone swipe -----------------------------------------------------------------------------
  // A sideways drag on the View bar moves between views like the Module pager moves
  // between Modules. While it runs, the pages in the track are frozen at their sides (`frozen`), as
  // the Module pager's `shown`, so the step swaps the current view without a page moving.
  interface Pane {
    view: TodoView;
    /** -1 left of the current page, 0 the current, 1 right of it. */
    side: -1 | 0 | 1;
  }
  const paneKey = (v: TodoView) => `${v.kind}:${v.id}`;
  let frozen = $state.raw<Pane[] | null>(null);
  const panes = $derived<Pane[]>(frozen ?? [{ view, side: 0 }]);
  const currentKey = $derived(paneKey(view));
  /** Where the page is while a swipe drags or settles it: the View bar's pill follows. */
  let progress = $state.raw<SwipeProgress | null>(null);

  const touchSwipe = swipeSurface({
    track: () => track,
    neighbours: () => ({
      prev: phoneSwipe(todoNav.view, -1)?.kind === 'view',
      next: phoneSwipe(todoNav.view, 1)?.kind === 'view',
    }),
    // Past Upcoming the Lists sheet opens: no page slides in, but the release may still step there.
    reach: () => ({ prev: phoneSwipe(todoNav.view, -1) !== null, next: phoneSwipe(todoNav.view, 1) !== null }),
    enabled: () => viewport.isPhone && slot.active && !todoSearch.active,
    show: (step) => {
      const base = frozen ?? [{ view: todoNav.view, side: 0 as const }];
      if (base.some((p) => p.side === step)) return void (frozen = base);
      const to = phoneSwipe(todoNav.view, step);
      if (to?.kind !== 'view') return;
      frozen = [...base, { view: to.view, side: step }].sort((a, b) => a.side - b.side);
    },
    onstep: (step) => {
      const to = phoneSwipe(todoNav.view, step);
      if (to?.kind === 'lists') listsOpen = true;
      else if (to?.kind === 'view') {
        flushSync(() => {
          todoNav.go(to.view);
          frozen = null;
        });
      }
    },
    onrest: () => (frozen = null),
    onprogress: (p) => (progress = p),
  });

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
    untrack(() => currentScroller()?.scrollTo({ top: 0, behavior: reduce ? 'auto' : 'smooth' }));
  });

  /** The day and List a Task added from this view gets. */
  const herePlace = () =>
    addPlaceFor(todoNav.view, todoClock.today, addDays(todoClock.today, 1));
  // Q and "New task" on Mac and web float Quick add for this view's place.
  $effect(() => {
    quickAdd.viewPlace = herePlace;
    return () => {
      quickAdd.viewPlace = null;
    };
  });

  /** The + button: the capture box in a bottom sheet, for the place this view stands for. */
  function addHere() {
    const place = herePlace();
    quickAdd.openFloating(place.date, place.listId);
  }

  let keys = IDLE_KEYS;

  /** The Task of a Sub-task row inside the open sheet that `el` is in, else null. */
  function subRowOf(el: Element | null): Task | null {
    if (taskSheet.id === null || !el?.closest('[data-task-sheet]')) return null;
    const task = taskRows.get(el.closest<HTMLElement>('[data-task-row]')?.dataset.taskRow);
    return task && task.id !== taskSheet.id ? task : null;
  }

  /** The Task a key means: the one with the focus ring or focus, else none. */
  function keyTarget(e: KeyboardEvent): { task: Task | null; reach: KeyScene['target'] } {
    const el = e.target instanceof Element ? e.target : null;
    // A Sub-task row in the modal's list is its own target; any other key there means the sheet's Task.
    const subRow = subRowOf(el);
    if (subRow) return { task: subRow, reach: 'ring' };
    // The sheet's own Task, unless focus is in a picker or Dialog opened over it.
    if (taskSheet.id !== null) return { task: taskSheet.task, reach: 'ring' };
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
        subRow: sheetOpen && subRowOf(el) !== null,
        onControl: el?.closest('button, a, [role="checkbox"], summary') != null,
        subtask: task !== null && task.parent_id !== null && task.depth > 0,
      },
    };
  }

  function onkeydown(e: KeyboardEvent) {
    const { scene, task } = sceneFor(e);
    const result = reduceKey(keys, e, scene, Date.now());
    keys = result.state;
    // ⌘[ outdents a Sub-task with the ring (above); on any other Task or none it is Back.
    if (
      !result.action &&
      e.metaKey &&
      e.key === '[' &&
      !isTyping(e.target) &&
      canStepBack() &&
      todoNav.back()
    ) {
      e.preventDefault();
      return;
    }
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
    // With the sheet open the ring is its own business: the list behind it must not take the focus.
    const settle = () =>
      taskSheet.id === null && taskFocus.id === task.id && taskFocus.keepAfter(task.id, next);
    switch (action.type) {
      case 'complete':
        void (task.state === 'open' ? tickTask(task) : untickTask(task)).then(settle);
        break;
      case 'wont':
        void wontDoTask(task).then(settle);
        break;
      case 'open':
        taskSheet.open(task.id, taskSheet.id !== null ? 'modal' : 'list');
        break;
      case 'quick-edit':
        quickEditing.start(task.id);
        break;
      case 'when':
        taskRows.pickers(task.id)?.when();
        break;
      case 'day':
        void dateTaskSmart(task).then(settle);
        break;
      case 'comment':
        taskSheet.openToComment(task.id);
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
      case 'tree':
        walkTree(task, action.dir);
        break;
      case 'indent':
        void drag.keyboardIndent(task, action.dir).then((moved) => moved && taskFocus.focus(task.id));
        break;
      case 'delete':
        void deleteTaskWithUndo(task).then((ok) => ok && settle());
        break;
    }
  }

  /** → ←: folds, unfolds and steps the ring through a Task's Sub-tasks, like a file tree. */
  function walkTree(task: Task, dir: 'right' | 'left') {
    const rows = taskFocus.ids().flatMap((id) => taskRows.get(id) ?? []);
    const step = treeStep(rows, task.id, dir);
    if (step?.type === 'ring') taskFocus.focus(step.id);
    else if (step) void toggleCollapsed(task);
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

<div class="relative flex h-full flex-col desktop:[--page-width:var(--todo-page-width)]" {@attach isMobileOs ? undefined : tabStroke}>
  {#if !viewport.isPhone}
    <!-- The bar reserves the same gutters as the page's scroller, so both columns line up. -->
    <div class="shrink-0 overflow-y-hidden px-(--pad) pt-(--page-top) [scrollbar-gutter:stable_both-edges]" inert={todoSearch.active}>
      <div class="page-column"><TodoBar /></div>
    </div>
  {/if}
  <div
    class="relative min-h-0 flex-1 overflow-x-clip"
    inert={todoSearch.active}
    aria-hidden={todoSearch.active}
  >
    <div bind:this={track} class="relative h-full">
      {#each panes as pane (paneKey(pane.view))}
        {@const shown = paneKey(pane.view) === currentKey}
        <div
          data-task-scope={shown ? 'view' : undefined}
          data-page-scroller="todo:{pane.view.kind}:{pane.view.id}"
          class="selectable absolute top-0 h-full w-full overflow-y-auto px-(--pad) pb-(--pad) phone:pt-(--page-top) phone:pb-24 phone:[scrollbar-width:none] desktop:[scrollbar-gutter:stable_both-edges]"
          style:left={pane.side === 0 ? undefined : `${pane.side * 100}%`}
          style:touch-action="pan-y"
          inert={!shown}
          aria-hidden={shown ? undefined : true}
        >
          {#if pane.view.kind === 'list'}
            <ListPage id={pane.view.id} />
          {:else if pane.view.id === 'inbox'}
            <InboxPage />
          {:else if pane.view.id === 'all'}
            <AllPage />
          {:else if pane.view.id === 'today'}
            <TodayPage />
          {:else if pane.view.id === 'upcoming'}
            <UpcomingPage />
          {:else}
            <DonePage />
          {/if}
        </div>
      {/each}
    </div>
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
    <!-- The only surface of the phone's view swipe: a drag on the list is the Module pager's. -->
    <div class="shrink-0" {@attach touchSwipe}>
      <ViewBar onmore={() => (listsOpen = true)} moreOpen={listsOpen} {progress} />
    </div>
  {/if}
</div>

<ListsSheet bind:open={listsOpen} />

{#if taskSheet.id !== null}
  <TaskSheet id={taskSheet.id} />
{/if}
<OpenStepsDialog />
<DeleteTreeDialog />
<DragLayer kind="task" />
