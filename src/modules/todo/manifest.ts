import Plus from '~icons/lucide/plus';
import SquareCheckBig from '~icons/lucide/square-check-big';
import { keyLabel } from '../../lib/module-key';
import { isMac } from '../../lib/platform';
import type { ModuleAction, ModuleContext, ModuleManifest } from '../../lib/router';
import { todoActivityKinds, todoActivityRestore } from './activity-kinds';
import { useTodoBadge } from './badge.svelte';
import { openTodoLink } from './deep-link';
import { todoNav } from './nav.svelte';
import { addTaskFromPalette, previewAddTask } from './palette-add';
import { quickAdd } from './quick-add.svelte';
import { todoSearch } from './search.svelte';
import type { GoTarget } from './task-keymap';
import { taskSheet } from './task-sheet.svelte';
import { VIEW_ICONS } from './view-icons';
import { SMART_VIEWS, smartView } from './views';

/** ⌘K's "Go to Today" and the rest, with their ⌥ key (the G chords, on Todo's pages, do the same). */
const GO_CHORDS: Record<GoTarget, string> = {
  today: keyLabel({ key: 't' }, isMac),
  upcoming: keyLabel({ key: 'u' }, isMac),
  inbox: keyLabel({ key: 'i' }, isMac),
  all: 'G A',
  done: 'G D',
};

/** Q and ⌥Q: capture in place inside Todo, a floating box elsewhere. */
const quickAddHere = (ctx: ModuleContext) => quickAdd.request(ctx.isActive('/todo'));

/** ⌥T, ⌥I, ⌥U: a Todo view, from anywhere. */
function goTodo(view: 'today' | 'inbox' | 'upcoming', ctx: ModuleContext) {
  todoNav.go(smartView(view));
  ctx.navigate('/todo');
}

const goActions: ModuleAction[] = SMART_VIEWS.map((v) => ({
  id: `go-${v.id}`,
  label: `Go to ${v.label}`,
  icon: VIEW_ICONS[v.id],
  shortcut: GO_CHORDS[v.id],
  run: (ctx) => {
    todoNav.go(smartView(v.id));
    ctx.navigate('/todo');
  },
}));

export const todoManifest: ModuleManifest = {
  id: 'todo',
  name: 'Todo',
  icon: SquareCheckBig,
  accentVar: '--hue-todo',
  activityKinds: todoActivityKinds,
  activityRestore: todoActivityRestore,
  routes: [{ path: '/todo', component: () => import('./TodoPage.svelte') }],
  nav: { order: 30 },
  useBadge: useTodoBadge,
  homeCard: () => import('./HomeCard.svelte'),
  // "+ New task Q" in the top bar of pages that opt in (the Journal); outside Todo it opens Quick add.
  topBarAction: () => import('./NewTaskButton.svelte'),
  topBarActionOnOwnPage: true,
  // ADR 0011. Q (and ⌥Q, which also works while typing) adds a Task from anywhere: in place inside
  // Todo, in a floating box elsewhere. ⌥T, ⌥I, ⌥U go to Today, Inbox, Upcoming; the row keys stay
  // page-local.
  moduleKeys: [
    { key: 'q', run: quickAddHere },
    { key: 't', navId: 'todo', goto: 'Todo (Today)', run: (ctx) => goTodo('today', ctx) },
    { key: 'i', goto: 'Todo Inbox', run: (ctx) => goTodo('inbox', ctx) },
    { key: 'u', goto: 'Todo Upcoming', run: (ctx) => goTodo('upcoming', ctx) },
  ],
  bareKeys: [
    { key: 'q', run: quickAddHere },
    { key: '/', when: (ctx) => ctx.isActive('/todo'), run: () => todoSearch.open() },
  ],
  overlay: () => import('./TodoOverlay.svelte'),
  // The Todo widget's taps: mnemora://todo?view=...&task=...
  openLink: openTodoLink,
  // The phone tab: tapped inside Todo it goes to Today at the top (L5); held, it opens Quick add
  // from any page, the phone's Q (C19d).
  phoneTab: {
    onActiveTap: () => todoNav.home(),
    onLongPress: () => quickAdd.openFloating(null, null, true),
  },
  paletteActions: [
    ...goActions,
    {
      // Shown once something is typed: ⌘K, "Call mum tomorrow 6pm p2", Enter adds it, read like
      // the capture box reads it, and the line beside it says how.
      id: 'add',
      label: 'Add task',
      icon: Plus,
      queryLabel: (query) => `Add task: “${query}”`,
      queryPreview: previewAddTask,
      run: (ctx, query) =>
        void addTaskFromPalette(
          query,
          (id) =>
            ctx.isActive('/todo')
              ? taskSheet.open(id)
              : ctx.navigate(`/todo?task=${encodeURIComponent(id)}`),
          (view) => {
            todoNav.go(view);
            if (!ctx.isActive('/todo')) ctx.navigate('/todo');
          },
        ),
    },
  ],
  settingsSection: {
    label: 'Todo',
    icon: SquareCheckBig,
    component: () => import('./TodoSettings.svelte'),
  },
};
