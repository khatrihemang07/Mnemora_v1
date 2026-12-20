import { keyLabel } from '../lib/module-key';
import { isMac, shortcutLabel } from '../lib/platform';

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
}
export interface ShortcutGroup {
  title: string;
  rows: ShortcutRow[];
}

const alt = (key: string) => keyLabel({ key }, isMac);

/** Settings ▸ Shortcuts, grouped as the person looks for them. */
export const SHORTCUT_GROUPS: ShortcutGroup[] = [
  {
    title: 'Navigate',
    rows: [
      { label: 'Command palette', keys: shortcutLabel('K') },
      { label: 'Toggle sidebar', keys: shortcutLabel('\\') },
      { label: 'Go to Home', keys: alt('H') },
      { label: 'Go to Journal (on the Journal: focus the composer)', keys: alt('J') },
      { label: 'Go to Todo (Today)', keys: alt('T') },
      { label: 'Go to Todo Inbox', keys: alt('I') },
      { label: 'Go to Todo Upcoming', keys: alt('U') },
      { label: 'Go to AI', keys: alt('A') },
      { label: 'Go to Reflections', keys: alt('R') },
      { label: 'Go to Activity', keys: alt('Y') },
      { label: 'Go to Sync', keys: alt('S') },
      { label: 'Go to Settings', keys: keyLabel({ key: ',', mod: 'primary' }, isMac) },
      { label: 'Search the open page', keys: '/' },
      { label: 'Open Keyboard shortcuts in Settings', keys: '?' },
    ],
  },
  {
    title: 'Create',
    rows: [
      {
        label: 'New Journal Entry (works while typing with the Option key)',
        keys: ['N', alt('N')],
      },
      { label: 'Quick add a Task (works while typing with the Option key)', keys: ['Q', alt('Q')] },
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
    rows: [
      { label: 'Search', keys: shortcutLabel('F') },
      { label: 'Go to date', keys: shortcutLabel('G') },
      { label: 'Finish writing and keep focus', keys: ['Enter', shortcutLabel('↵')] },
      { label: 'New line while writing', keys: 'Shift+Enter' },
      { label: 'Save, clear and leave the composer', keys: 'Esc' },
      { label: 'Move between Entries', keys: ['↑', '↓'] },
      { label: 'From the empty composer to the newest Entry', keys: '↑' },
    ],
  },
  {
    title: 'Todo',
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
        keys: [isMac ? '⌥↵' : 'Alt+Enter', '⇧F10'],
      },
      { label: 'Todo: move the focus ring between Tasks', keys: ['↑', '↓'] },
      { label: 'Todo: complete or reopen the Task', keys: 'Space' },
      { label: 'Todo: Won’t do the Task (Skip a repeating one)', keys: '⇧Space' },
      { label: 'Todo: open the Task', keys: 'Enter' },
      { label: 'Todo: quick edit the Task', keys: 'E' },
      { label: 'Todo: pick a date (When)', keys: 'D' },
      { label: 'Todo: set due today (or tomorrow)', keys: 'T' },
      { label: 'Todo: move to a List', keys: 'M' },
      { label: 'Todo: set Priority 1 to 4', keys: '1–4' },
      {
        label: 'Todo: reorder within its group',
        keys: [isMac ? '⌥↑' : 'Alt+↑', isMac ? '⌥↓' : 'Alt+↓'],
      },
      {
        label: 'Todo: move a List in the Lists menu (Manual sort)',
        keys: [isMac ? '⌥↑' : 'Alt+↑', isMac ? '⌥↓' : 'Alt+↓'],
      },
      { label: 'Todo: delete (Undo)', keys: ['⌫', 'Delete'] },
      { label: 'Todo: clear the focus ring', keys: 'Esc' },
      { label: 'Journal: edit the focused Entry', keys: 'Enter' },
      { label: 'Journal: delete the focused Entry', keys: '⌫' },
      { label: 'Journal: move the focused Entry', keys: 'M' },
      { label: 'Journal: copy the focused Entry', keys: 'C' },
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
        keys: [isMac ? '⌥' : 'Alt', 'Scroll'],
      },
      {
        label:
          'Move between views, tabs, sections, periods and months (the page follows the fingers)',
        keys: 'Two-finger swipe',
      },
    ],
  },
];
