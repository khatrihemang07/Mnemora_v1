import { describe, expect, it } from 'vitest';
import { resolveShortcut, SHORTCUT_GROUPS, shortcutGroupsFor } from './shortcuts';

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

describe('SHORTCUT_GROUPS', () => {
  const rows = SHORTCUT_GROUPS.flatMap((g) => g.rows);
  it('lists the groups in reading order', () => {
    expect(SHORTCUT_GROUPS.map((g) => g.title).slice(0, 2)).toEqual(['Navigate', 'Create']);
    expect(SHORTCUT_GROUPS.at(-1)?.title).toBe('Gestures');
  });
  it('gives every row a distinct label', () => {
    const labels = rows.map((r) => r.label);
    expect(new Set(labels).size).toBe(labels.length);
  });
  it('names Module jumps with the Option key, never a bare letter', () => {
    const go = rows.filter((r) => r.label.startsWith('Go to ') && r.label !== 'Go to date');
    for (const r of go) expect(String(r.keys)).toMatch(/^(⌥|Alt\+|⌘|Ctrl\+)/);
  });
});

describe('shortcutGroupsFor', () => {
  const labels = (ids: string[]) =>
    shortcutGroupsFor(SHORTCUT_GROUPS, ids).flatMap((g) => g.rows.map((r) => r.label));

  it('drops the keys of a Module that is off', () => {
    const on = labels(['home', 'journal']);
    expect(on).toContain('Go to Journal (on the Journal: focus the composer)');
    expect(on).not.toContain('Go to Sync');
    expect(on).not.toContain('Go to Activity');
    expect(on).not.toContain('Go to Todo Inbox');
    expect(on).not.toContain('Quick add a Task (works while typing with the Option key)');
  });
  it('keeps the rows that belong to no Module, and drops groups left empty', () => {
    const titles = shortcutGroupsFor(SHORTCUT_GROUPS, []).map((g) => g.title);
    expect(titles).toContain('Navigate');
    expect(titles).not.toContain('Journal');
    expect(titles).not.toContain('AI');
    expect(labels(['sync'])).toContain('Go to Sync');
  });
});
