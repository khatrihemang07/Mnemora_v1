import { keyLabel } from '../lib/module-key';
import { isMac, shortcutLabel } from '../lib/platform';
import type { ModuleManifest } from '../lib/router';

export type ShortcutAction = { type: 'palette' } | { type: 'sidebar' };

type KeyLike = Pick<KeyboardEvent, 'key' | 'code' | 'metaKey' | 'ctrlKey' | 'altKey' | 'shiftKey'>;

/**
 * Cmd on macOS, Ctrl elsewhere. Matches the physical key (`code`) as well as the character
 * (`key`). Only the palette and the sidebar are resolved here; Module keys (⌥H and the rest) are claimed in manifests (ADR 0011).
 * `\` accepts Alt/Shift, because on some layouts that key is only reachable with them.
 */
export function resolveShortcut(e: KeyLike, mac: boolean): ShortcutAction | null {
  if (mac ? !e.metaKey : !e.ctrlKey) return null;
  if (e.code === 'Backslash' || e.key === '\\') return { type: 'sidebar' };
  if (e.altKey || e.shiftKey) return null;
  if (e.code === 'KeyK' || e.key === 'k') return { type: 'palette' };
  return null;
}

export interface ShortcutRow {
  label: string;
  keys: string | string[];
  /** The Module the key belongs to: the row shows only while that Module is on. Absent: always. */
  module?: string;
}
export interface ShortcutGroup {
  title: string;
  rows: ShortcutRow[];
  /** Same, for a whole group. */
  module?: string;
}

/** The groups and rows whose Module is in `enabledIds` (or that belong to none); empty groups drop out. */
export function shortcutGroupsFor(
  groups: ShortcutGroup[],
  enabledIds: readonly string[],
): ShortcutGroup[] {
  const on = (id: string | undefined) => id === undefined || enabledIds.includes(id);
  return groups
    .filter((g) => on(g.module))
    .map((g) => ({ ...g, rows: g.rows.filter((r) => on(r.module)) }))
    .filter((g) => g.rows.length > 0);
}

/** The Option key's label with `key` after it: "⌥↑" on a Mac, "Alt+↑" elsewhere; with none, "⌥" / "Alt". */
export const altLabel = (key = '', mac = isMac): string =>
  mac ? `⌥${key}` : key ? `Alt+${key}` : 'Alt';

/** Where the Navigate group's Module jumps go, between "Toggle sidebar" and "Search the open page". */
const AFTER_NAVIGATE = 'Toggle sidebar';

/** The "Go to ..." rows of the enabled Modules' jump keys (`moduleKeys` with a `goto`), in nav order. */
export function goToRows(enabled: readonly ModuleManifest[], mac = isMac): ShortcutRow[] {
  return [...enabled]
    .sort((a, b) => a.nav.order - b.nav.order)
    .flatMap((m) =>
      (m.moduleKeys ?? []).flatMap((k) =>
        k.goto ? [{ label: `Go to ${k.goto}`, keys: keyLabel(k, mac), module: m.id }] : [],
      ),
    );
}

/** Settings ▸ Shortcuts for the enabled Modules: the fixed groups with their jump keys put in. */
export function shortcutGroupsOf(enabled: readonly ModuleManifest[]): ShortcutGroup[] {
  const groups = SHORTCUT_GROUPS.map((g) => {
    if (g.title !== 'Navigate') return g;
    const at = g.rows.findIndex((r) => r.label === AFTER_NAVIGATE);
    const rows = [...g.rows];
    rows.splice(at + 1, 0, ...goToRows(enabled));
    return { ...g, rows };
  });
  return shortcutGroupsFor(
    groups,
    enabled.map((m) => m.id),
  );
}

/** Settings ▸ Shortcuts, grouped as the person looks for them. */
export const SHORTCUT_GROUPS: ShortcutGroup[] = [
  {
    title: 'Navigate',
    rows: [
      { label: 'Command palette', keys: shortcutLabel('K') },
      { label: 'Toggle sidebar', keys: shortcutLabel('\\') },
      { label: 'Search the open page', keys: '/' },
      { label: 'Open Keyboard shortcuts in Settings', keys: '?' },
    ],
  },
  {
    title: 'Create',
    rows: [
      {
        label: 'New Journal Entry (works while typing with the Option key)',
        keys: ['N', altLabel('N')],
        module: 'journal',
      },
      {
        label: 'Quick add a Task (works while typing with the Option key)',
        keys: ['Q', altLabel('Q')],
        module: 'todo',
      },
    ],
  },
  {
    title: 'Undo',
    rows: [
      {
        label: 'Undo my latest change on this device (outside text boxes)',
        keys: shortcutLabel('Z'),
      },
      { label: 'Redo it', keys: isMac ? '⇧⌘Z' : 'Ctrl+Shift+Z' },
    ],
  },
  {
    title: 'Journal',
    module: 'journal',
    rows: [
      { label: 'Search', keys: shortcutLabel('F') },
      { label: 'Go to date', keys: shortcutLabel('G') },
      { label: 'Finish writing and keep focus', keys: ['Enter', shortcutLabel('↵')] },
      { label: 'New line while writing', keys: 'Shift+Enter' },
      { label: 'Leave the composer for the Entries (the draft stays)', keys: 'Esc' },
      { label: 'Move between Entries', keys: ['↑', '↓'] },
      { label: 'From the composer’s first line to the newest Entry (the draft stays)', keys: '↑' },
    ],
  },
  {
    title: 'Todo',
    module: 'todo',
    rows: [
      { label: 'Search Tasks', keys: shortcutLabel('F') },
      {
        label: 'G, then T U I A or D goes to Today, Upcoming, Inbox, All or Done',
        keys: ['G', 'T U I A D'],
      },
      {
        label: 'In a Task sheet, show the previous or next Task',
        keys: [shortcutLabel('↑'), shortcutLabel('↓')],
      },
      { label: 'In a Task sheet, close it', keys: [shortcutLabel('↵'), 'Esc'] },
    ],
  },
  {
    title: 'AI',
    module: 'ai',
    rows: [
      { label: 'Start a new Conversation (on the AI page)', keys: 'C' },
      { label: 'Focus the question box (on the AI page)', keys: '/' },
      { label: 'Reflections: back or forward a period', keys: ['←', '→'] },
      { label: 'Reflections: Day, Week or Month', keys: ['D', 'W', 'M'] },
      { label: 'Reflections: back to today', keys: '.' },
    ],
  },
  {
    title: 'Lists and rows',
    rows: [
      { label: 'Leave a text box for the list (the text stays)', keys: 'Esc' },
      { label: 'Enter the page’s list when nothing is focused', keys: ['↑', '↓'] },
      { label: 'Step through the focused row’s buttons', keys: ['Tab', '⇧Tab'] },
      {
        label: 'Open the focused row’s menu',
        keys: [isMac ? '⌥↵' : altLabel('Enter'), '⇧F10'],
      },
      { label: 'Todo: move the focus ring between Tasks', keys: ['↑', '↓'], module: 'todo' },
      { label: 'Todo: complete or reopen the Task', keys: 'Space', module: 'todo' },
      { label: 'Todo: Won’t do the Task (Skip a repeating one)', keys: '⇧Space', module: 'todo' },
      { label: 'Todo: open the Task', keys: 'Enter', module: 'todo' },
      { label: 'Todo: quick edit the Task', keys: 'E', module: 'todo' },
      { label: 'Todo: pick a date (When)', keys: 'D', module: 'todo' },
      { label: 'Todo: set due today (or tomorrow)', keys: 'T', module: 'todo' },
      { label: 'Todo: move to a List', keys: 'M', module: 'todo' },
      { label: 'Todo: set Priority 1 to 4', keys: '1–4', module: 'todo' },
      {
        label: 'Todo: reorder within its group',
        keys: [altLabel('↑'), altLabel('↓')],
        module: 'todo',
      },
      { label: 'Todo: unfold, or step into, the Sub-tasks', keys: '→', module: 'todo' },
      { label: 'Todo: fold the Sub-tasks, or step to the parent', keys: '←', module: 'todo' },
      {
        label: 'Todo: make it a Sub-task of the Task above',
        keys: isMac ? '⌘]' : 'Ctrl+]',
        module: 'todo',
      },
      {
        label: 'Todo: move a Sub-task up a level',
        keys: isMac ? '⌘[' : 'Ctrl+[',
        module: 'todo',
      },
      {
        label: 'Todo: move a List in the Lists menu (Manual sort)',
        keys: [altLabel('↑'), altLabel('↓')],
        module: 'todo',
      },
      { label: 'Todo: delete (Undo)', keys: ['⌫', 'Delete'], module: 'todo' },
      { label: 'Todo: clear the focus ring', keys: 'Esc', module: 'todo' },
      { label: 'Journal: edit the focused Entry', keys: 'Enter', module: 'journal' },
      { label: 'Journal: delete the focused Entry', keys: '⌫', module: 'journal' },
      { label: 'Journal: move the focused Entry', keys: 'M', module: 'journal' },
      { label: 'Journal: copy the focused Entry', keys: 'C', module: 'journal' },
    ],
  },
  {
    title: 'Settings',
    rows: [
      { label: 'Save the changes (while the Save bar shows)', keys: shortcutLabel('S') },
      { label: 'Walk the sections (the page shows the one you are on)', keys: ['↑', '↓'] },
    ],
  },
  {
    title: 'Gestures',
    rows: [
      {
        label: 'Move to the Module below or above (the page follows the fingers)',
        keys: [altLabel(), 'Scroll'],
      },
      {
        label:
          'Move between views, tabs, sections, periods and months (the page follows the fingers)',
        keys: 'Two-finger swipe',
      },
    ],
  },
];
