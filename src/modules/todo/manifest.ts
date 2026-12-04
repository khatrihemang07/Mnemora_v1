import Plus from '~icons/lucide/plus';
import SquareCheckBig from '~icons/lucide/square-check-big';
import type { ModuleAction, ModuleManifest } from '../../lib/router';
import { todoActivityKinds, todoActivityRestore } from './activity-kinds';
import { useTodoBadge } from './badge.svelte';
import { openTodoLink } from './deep-link';
import { todoNav } from './nav.svelte';
import { addTaskFromPalette, previewAddTask } from './palette-add';
import { quickAdd } from './quick-add.svelte';
import { todoSearch } from './search.svelte';
import { taskFocus } from './task-focus.svelte';
import { bareTodayFires, type GoTarget } from './task-keymap';
import { VIEW_ICONS } from './view-icons';
import { SMART_VIEWS, smartView } from './views';

/** ⌘K's "Go to Today" and the rest: the G chords' twins, from anywhere in the app. */
const GO_CHORDS: Record<GoTarget, string> = {
  today: 'G T',
  upcoming: 'G U',
  inbox: 'G I',
  all: 'G A',
  done: 'G D',
};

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
  // Bare keys (ADR 0011). Q adds a Task from anywhere: in place inside Todo, in a floating box
  // elsewhere. T yields to the focus ring, whose row keys (T sets a Task due today) win.
  bareKeys: [
    { key: 'q', run: (ctx) => quickAdd.request(ctx.isActive('/todo')) },
    {
      key: 't',
      when: (ctx) => bareTodayFires(ctx.isActive('/todo'), taskFocus.id !== null),
      run: (ctx) => {
        todoNav.go(smartView('today'));
        ctx.navigate('/todo');
      },
    },
    {
      key: 'i',
      run: (ctx) => {
        todoNav.go(smartView('inbox'));
        ctx.navigate('/todo');
      },
    },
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
      run: (_ctx, query) => void addTaskFromPalette(query),
    },
  ],
  settingsSection: {
    label: 'Todo',
    icon: SquareCheckBig,
    component: () => import('./TodoSettings.svelte'),
  },
  navTree: {
    tree: () => import('./TodoTree.svelte'),
    flyout: () => import('./TodoFlyout.svelte'),
  },
};
