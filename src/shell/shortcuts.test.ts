import { describe, expect, it } from 'vitest';
import type { ModuleManifest } from '../lib/router';
import {
  altLabel,
  goToRows,
  resolveShortcut,
  SHORTCUT_GROUPS,
  shortcutGroupsFor,
  shortcutGroupsOf,
} from './shortcuts';

type Mods = Partial<Record<'metaKey' | 'ctrlKey' | 'altKey' | 'shiftKey', boolean>>;
const key = (k: string, mods: Mods = {}, code = '') => ({
  key: k,
  code,
  metaKey: false,
  ctrlKey: false,
  altKey: false,
  shiftKey: false,
  ...mods,
});

describe('resolveShortcut', () => {
  it('uses Meta on macOS', () => {
    expect(resolveShortcut(key('k', { metaKey: true }), true)).toEqual({ type: 'palette' });
    expect(resolveShortcut(key('k', { ctrlKey: true }), true)).toBeNull();
  });
  it('uses Ctrl elsewhere', () => {
    expect(resolveShortcut(key('k', { ctrlKey: true }), false)).toEqual({ type: 'palette' });
    expect(resolveShortcut(key('k', { metaKey: true }), false)).toBeNull();
  });
  it('maps the palette and the sidebar', () => {
    expect(resolveShortcut(key('\\', { metaKey: true }), true)).toEqual({ type: 'sidebar' });
  });
  it('no longer maps the old navigation and create keys (they are bare keys now)', () => {
    expect(resolveShortcut(key('n', { metaKey: true }), true)).toBeNull();
    expect(resolveShortcut(key('3', { metaKey: true }), true)).toBeNull();
    expect(resolveShortcut(key(',', { metaKey: true }), true)).toBeNull();
  });
  it('ignores plain keys and Alt/Shift combos on letters', () => {
    expect(resolveShortcut(key('k'), true)).toBeNull();
    expect(resolveShortcut(key('k', { metaKey: true, shiftKey: true }, 'KeyK'), true)).toBeNull();
  });
});

describe('resolveShortcut by physical key', () => {
  it('matches e.code when the produced character differs', () => {
    const meta = { metaKey: true };
    expect(resolveShortcut(key('«', meta, 'Backslash'), true)).toEqual({ type: 'sidebar' });
    expect(resolveShortcut(key('ç', meta, 'KeyK'), true)).toEqual({ type: 'palette' });
    expect(resolveShortcut(key('ñ', meta, 'KeyN'), true)).toBeNull();
  });
  it('lets Backslash through with Shift or Alt (layouts that need them)', () => {
    expect(resolveShortcut(key('|', { metaKey: true, altKey: true }, 'Backslash'), true)).toEqual({
      type: 'sidebar',
    });
  });
  it('rejects unrelated codes', () => {
    expect(resolveShortcut(key('x', { metaKey: true }, 'KeyX'), true)).toBeNull();
  });
});

const run = () => {};
const mod = (id: string, order: number, moduleKeys: ModuleManifest['moduleKeys']) =>
  ({ id, name: id, nav: { order }, routes: [], moduleKeys }) as unknown as ModuleManifest;
const home = mod('home', 10, [{ key: 'h', goto: 'Home', run }]);
const todo = mod('todo', 30, [
  { key: 'q', run },
  { key: 't', goto: 'Todo (Today)', run },
  { key: 'i', goto: 'Todo Inbox', run },
]);
const settings = mod('settings', 100, [{ key: ',', mod: 'primary', goto: 'Settings', run }]);

describe('altLabel', () => {
  it('writes the Option key as the platform does', () => {
    expect(altLabel('↑', true)).toBe('⌥↑');
    expect(altLabel('↑', false)).toBe('Alt+↑');
    expect(altLabel('', true)).toBe('⌥');
    expect(altLabel('', false)).toBe('Alt');
  });
});

describe('goToRows', () => {
  it('derives a row from each jump key that names a place, in nav order', () => {
    const rows = goToRows([settings, todo, home], true);
    expect(rows.map((r) => [r.label, r.keys, r.module])).toEqual([
      ['Go to Home', '⌥H', 'home'],
      ['Go to Todo (Today)', '⌥T', 'todo'],
      ['Go to Todo Inbox', '⌥I', 'todo'],
      ['Go to Settings', '⌘,', 'settings'],
    ]);
  });
  it('writes Alt and Ctrl off a Mac', () => {
    expect(goToRows([home, settings], false).map((r) => r.keys)).toEqual(['Alt+H', 'Ctrl+,']);
  });
  it('has no row for a Module that is off', () => {
    expect(goToRows([home], true).map((r) => r.label)).toEqual(['Go to Home']);
  });
});

describe('SHORTCUT_GROUPS', () => {
  it('lists the groups in reading order', () => {
    expect(SHORTCUT_GROUPS.map((g) => g.title).slice(0, 2)).toEqual(['Navigate', 'Create']);
    expect(SHORTCUT_GROUPS.at(-1)?.title).toBe('Gestures');
  });
  it('gives every row a distinct label', () => {
    const labels = shortcutGroupsOf([home, todo, settings]).flatMap((g) =>
      g.rows.map((r) => r.label),
    );
    expect(new Set(labels).size).toBe(labels.length);
  });
});

describe('shortcutGroupsOf', () => {
  it('puts the jump keys of the enabled Modules into Navigate, after Toggle sidebar', () => {
    const navigate = shortcutGroupsOf([home, todo]).find((g) => g.title === 'Navigate');
    const labels = navigate?.rows.map((r) => r.label) ?? [];
    const at = labels.indexOf('Toggle sidebar');
    expect(labels.slice(at + 1, at + 4)).toEqual([
      'Go to Home',
      'Go to Todo (Today)',
      'Go to Todo Inbox',
    ]);
    expect(labels).not.toContain('Go to Settings');
  });
});

describe('shortcutGroupsFor', () => {
  const labels = (ids: string[]) =>
    shortcutGroupsFor(SHORTCUT_GROUPS, ids).flatMap((g) => g.rows.map((r) => r.label));

  it('drops the keys of a Module that is off', () => {
    const on = labels(['home', 'journal']);
    expect(on).toContain('Journal: edit the focused Entry');
    expect(on).not.toContain('Todo: quick edit the Task');
    expect(on).not.toContain('Quick add a Task (works while typing with the Option key)');
  });
  it('keeps the rows that belong to no Module, and drops groups left empty', () => {
    const titles = shortcutGroupsFor(SHORTCUT_GROUPS, []).map((g) => g.title);
    expect(titles).toContain('Navigate');
    expect(titles).not.toContain('Journal');
    expect(titles).not.toContain('AI');
  });
});
