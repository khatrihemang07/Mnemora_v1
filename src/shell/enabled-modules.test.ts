import { describe, expect, it } from 'vitest';
import type { ModuleKeyEvent } from '../lib/module-key';
import type { ModuleContext, ModuleManifest } from '../lib/router';
import {
  bareKeyFor,
  enabledModules,
  homeCards,
  journalCommentsOf,
  moduleKeyFor,
  moduleKeyLabelFor,
  moduleSettingsSections,
  overlayModules,
  redirectForDisabled,
  setModuleEnabled,
  setOptedIn,
  topBarActions,
} from './enabled-modules';

const comp = async () => ({ default: (() => {}) as never });
const mod = (id: string, order: number, extra: Partial<ModuleManifest> = {}): ModuleManifest => ({
  id,
  name: id,
  icon: {} as never,
  accentVar: `--hue-${id}`,
  routes: [{ path: `/${id}`, component: comp }],
  nav: { order },
  ...extra,
});

const home = mod('home', 10, { required: true, routes: [{ path: '/', component: comp }] });
const settings = mod('settings', 100, { required: true });
const journal = mod('journal', 20, {
  homeCard: comp,
  settingsSection: { label: 'Journal', icon: {} as never, component: comp },
});
const todo = mod('todo', 30, { homeCard: comp });
const all = [settings, todo, home, journal];
const ids = (ms: { id: string }[]) => ms.map((m) => m.id);

describe('enabledModules', () => {
  it('keeps every Module when nothing is disabled', () => {
    expect(ids(enabledModules(all, []))).toEqual(['settings', 'todo', 'home', 'journal']);
  });
  it('drops disabled Modules', () => {
    expect(ids(enabledModules(all, ['journal']))).toEqual(['settings', 'todo', 'home']);
  });
  it('never drops a required Module', () => {
    expect(ids(enabledModules(all, ['home', 'settings']))).toEqual([
      'settings',
      'todo',
      'home',
      'journal',
    ]);
  });
  it('ignores ids of Modules that no longer exist', () => {
    expect(ids(enabledModules(all, ['gone']))).toHaveLength(4);
  });
});

describe('setModuleEnabled', () => {
  it('adds a Module to the disabled list when switched off', () => {
    expect(setModuleEnabled([], 'journal', false)).toEqual(['journal']);
  });
  it('removes it when switched on', () => {
    expect(setModuleEnabled(['journal', 'todo'], 'journal', true)).toEqual(['todo']);
  });
  it('does not duplicate', () => {
    expect(setModuleEnabled(['journal'], 'journal', false)).toEqual(['journal']);
  });
});

describe('homeCards', () => {
  it('lists cards of Modules that have one, in nav order', () => {
    expect(homeCards(all).map((c) => c.id)).toEqual(['journal', 'todo']);
  });
  it('puts a card that asks to come first before the others, still in nav order', () => {
    const ai = mod('ai', 40, { homeCard: comp, homeCardFirst: true });
    expect(homeCards([...all, ai]).map((c) => c.id)).toEqual(['ai', 'journal', 'todo']);
  });
  it('omits cards of disabled Modules', () => {
    expect(homeCards(enabledModules(all, ['journal'])).map((c) => c.id)).toEqual(['todo']);
  });
});

describe('moduleSettingsSections', () => {
  it('returns the sections of enabled Modules that have one', () => {
    const out = moduleSettingsSections(all);
    expect(out.map((s) => [s.id, s.label])).toEqual([['journal', 'Journal']]);
  });
  it('omits sections of disabled Modules', () => {
    expect(moduleSettingsSections(enabledModules(all, ['journal']))).toEqual([]);
  });
});

describe('redirectForDisabled', () => {
  const enabled = enabledModules(all, ['journal']);
  it('sends a disabled Module route to Home', () => {
    expect(redirectForDisabled('/journal', all, enabled)).toBe('/');
  });
  it('covers sub-paths of a disabled Module', () => {
    expect(redirectForDisabled('/journal/2026-01-01', all, enabled)).toBe('/');
  });
  it('leaves enabled and unknown routes alone', () => {
    expect(redirectForDisabled('/todo', all, enabled)).toBeNull();
    expect(redirectForDisabled('/nowhere', all, enabled)).toBeNull();
  });
});

describe('bareKeyFor', () => {
  const ctx = {} as ModuleContext;
  const run = () => {};
  const keyed = mod('todo', 30, { bareKeys: [{ key: 'q', run }] });
  const other = mod('journal', 20, {
    bareKeys: [
      { key: 'n', run },
      { key: 'q', run: () => {} },
    ],
  });

  it('finds the Module that owns a key, in either case', () => {
    expect(bareKeyFor([keyed], 'q', ctx)?.run).toBe(run);
    expect(bareKeyFor([keyed], 'Q', ctx)?.run).toBe(run);
    expect(bareKeyFor([keyed], 'n', ctx)).toBeNull();
  });

  it('gives a contested key to the first Module by nav order', () => {
    expect(bareKeyFor([keyed, other], 'q', ctx)?.run).not.toBe(run);
    expect(bareKeyFor([keyed, other], 'n', ctx)).not.toBeNull();
  });

  it('forgets a Module that is switched off', () => {
    expect(bareKeyFor(enabledModules([keyed, other], ['journal']), 'q', ctx)?.run).toBe(run);
  });

  it('skips a claim whose when does not hold, and asks it with the context', () => {
    const onlyOnTodo = mod('todo', 20, {
      bareKeys: [{ key: '/', when: (c) => c === ctx, run }],
    });
    const fallback = mod('journal', 30, { bareKeys: [{ key: '/', run: () => {} }] });
    expect(bareKeyFor([onlyOnTodo, fallback], '/', ctx)?.run).toBe(run);
    expect(bareKeyFor([onlyOnTodo, fallback], '/', {} as ModuleContext)?.run).not.toBe(run);
    expect(bareKeyFor([onlyOnTodo], '/', {} as ModuleContext)).toBeNull();
  });
});

describe('bareKeyFor, a chord', () => {
  const ctx = {} as ModuleContext;
  const goActivity = () => {};
  const chorded = mod('activity', 50, { bareKeys: [{ key: 'y', after: 'g', run: goActivity }] });

  it('matches only right after its first key', () => {
    expect(bareKeyFor([chorded], 'y', ctx, 'g')?.run).toBe(goActivity);
    expect(bareKeyFor([chorded], 'Y', ctx, 'G'.toLowerCase())?.run).toBe(goActivity);
    expect(bareKeyFor([chorded], 'y', ctx)).toBeNull();
    expect(bareKeyFor([chorded], 'y', ctx, 'h')).toBeNull();
  });

  it('leaves the same key to a Module that claims it on its own', () => {
    const alone = mod('other', 60, { bareKeys: [{ key: 'y', run: () => {} }] });
    expect(bareKeyFor([chorded, alone], 'y', ctx, null)?.run).not.toBe(goActivity);
    expect(bareKeyFor([chorded, alone], 'y', ctx, 'g')?.run).toBe(goActivity);
  });
});

describe('overlayModules', () => {
  it('lists the enabled Modules that mount an overlay, in nav order', () => {
    const a = mod('a', 40, { overlay: comp });
    const b = mod('b', 25, { overlay: comp });
    expect(ids(overlayModules([a, journal, b]))).toEqual(['b', 'a']);
  });
});

describe('topBarActions', () => {
  const withButton = mod('todo', 30, { topBarAction: comp });
  const second = mod('later', 40, { topBarAction: comp });
  const enabled = [home, journal, withButton, second];
  it("lists the enabled Modules' buttons in nav order", () => {
    expect(ids(topBarActions([second, withButton, journal], '/journal'))).toEqual([
      'todo',
      'later',
    ]);
  });
  it('leaves out Modules without one, and the Module whose own page is showing', () => {
    expect(ids(topBarActions(enabled, '/journal'))).toEqual(['todo', 'later']);
    expect(ids(topBarActions(enabled, '/todo'))).toEqual(['later']);
    expect(ids(topBarActions(enabled, '/todo/inbox'))).toEqual(['later']);
  });
  it('is empty once the offering Module is off', () => {
    expect(
      topBarActions(enabledModules([home, journal, withButton], ['todo']), '/journal'),
    ).toEqual([]);
  });
});

describe('topBarActions for Quick add', () => {
  const entry = mod('journal', 20, { topBarAction: comp });
  const task = mod('todo', 30, { topBarAction: comp, topBarActionOnOwnPage: true });
  const enabled = [task, home, entry];
  it('puts New entry before New task on every page that is neither', () => {
    expect(ids(topBarActions(enabled, '/'))).toEqual(['journal', 'todo']);
    expect(ids(topBarActions(enabled, '/activity'))).toEqual(['journal', 'todo']);
  });
  it("leaves out the showing Module's own button unless it asks to stay: no New entry on the Journal, New task still on Todo", () => {
    expect(ids(topBarActions(enabled, '/journal'))).toEqual(['todo']);
    expect(ids(topBarActions(enabled, '/todo'))).toEqual(['journal', 'todo']);
    expect(ids(topBarActions(enabled, '/todo/inbox'))).toEqual(['journal', 'todo']);
  });
});

describe('default-off Modules', () => {
  const sync = mod('sync', 90, { defaultEnabled: false });
  const withSync = [...all, sync];

  it('are off until opted in', () => {
    expect(ids(enabledModules(withSync, []))).not.toContain('sync');
    expect(ids(enabledModules(withSync, [], ['sync']))).toContain('sync');
  });
  it('ignore the disabled list: only an opt-in turns them on', () => {
    expect(ids(enabledModules(withSync, ['sync'], ['sync']))).toContain('sync');
  });
  it('do not change a default-on Module, whatever is opted in', () => {
    expect(ids(enabledModules(withSync, ['todo'], ['todo']))).not.toContain('todo');
    expect(ids(enabledModules(withSync, [], ['todo']))).toContain('todo');
  });
  it('leave the opted-in list as a plain set of ids', () => {
    expect(setOptedIn([], 'sync', true)).toEqual(['sync']);
    expect(setOptedIn(['sync'], 'sync', true)).toEqual(['sync']);
    expect(setOptedIn(['sync', 'x'], 'sync', false)).toEqual(['x']);
  });
  it('send a switched-off Module URL home', () => {
    const everything = [home, settings, sync];
    expect(redirectForDisabled('/sync/log', everything, enabledModules(everything, []))).toBe('/');
    expect(
      redirectForDisabled('/sync/log', everything, enabledModules(everything, [], ['sync'])),
    ).toBeNull();
  });
});

describe('moduleKeyFor', () => {
  const ctx = {} as ModuleContext;
  const run = () => {};
  const ev = (code: string, mods: Partial<ModuleKeyEvent> = {}): ModuleKeyEvent => ({
    code,
    metaKey: false,
    ctrlKey: false,
    altKey: true,
    shiftKey: false,
    ...mods,
  });
  const todo = mod('todo', 30, { moduleKeys: [{ key: 't', run }] });
  const later = mod('later', 40, { moduleKeys: [{ key: 't', run: () => {} }] });
  const settings = mod('settings', 100, {
    moduleKeys: [{ key: ',', mod: 'primary', run }],
  });

  it('finds the claim for the physical key, whatever character it typed', () => {
    expect(moduleKeyFor([todo], ev('KeyT'), ctx, true)?.run).toBe(run);
    expect(moduleKeyFor([todo], ev('KeyH'), ctx, true)).toBeNull();
  });
  it('gives a contested key to the first Module by nav order, and forgets one switched off', () => {
    expect(moduleKeyFor([later, todo], ev('KeyT'), ctx, true)?.run).toBe(run);
    expect(
      moduleKeyFor(enabledModules([later, todo], ['todo']), ev('KeyT'), ctx, true)?.run,
    ).not.toBe(run);
  });
  it('skips a claim whose when does not hold', () => {
    const no = mod('todo', 30, { moduleKeys: [{ key: 't', when: () => false, run }] });
    expect(moduleKeyFor([no], ev('KeyT'), ctx, true)).toBeNull();
  });
  it('matches Settings on Cmd (Mac) or Ctrl (elsewhere) comma', () => {
    const meta = ev('Comma', { altKey: false, metaKey: true });
    const ctrl = ev('Comma', { altKey: false, ctrlKey: true });
    expect(moduleKeyFor([settings], meta, ctx, true)).not.toBeNull();
    expect(moduleKeyFor([settings], meta, ctx, false)).toBeNull();
    expect(moduleKeyFor([settings], ctrl, ctx, false)).not.toBeNull();
  });
});

describe('moduleKeyLabelFor', () => {
  const home = mod('home', 10, { moduleKeys: [{ key: 'h', navId: 'home', run: () => {} }] });
  it('gives the hint for a nav entry, by platform', () => {
    expect(moduleKeyLabelFor([home], 'home', true)).toBe('⌥H');
    expect(moduleKeyLabelFor([home], 'home', false)).toBe('Alt+H');
    expect(moduleKeyLabelFor([home], 'journal', true)).toBeUndefined();
  });
});

describe('journalCommentsOf (Todo off: the Journal is as before)', () => {
  const contribution = {
    key: (first: string, last: string) => ['todo', 'comments', first, last],
    load: async () => [],
    openTask: (id: string) => `/todo?task=${id}` as const,
    openTasks: async () => [],
    pickerRows: (tasks: { id: string; title: string; due: string | null }[]) => tasks,
    post: async () => null,
    standing: async () => ({ state: 'open' as const, title: '' }),
  };
  const withComments = mod('todo', 30, { journalComments: contribution });
  it('gives the Journal the Comments of an enabled Module that offers them', () => {
    expect(journalCommentsOf([journal, withComments])).toBe(contribution);
  });
  it('gives nothing once that Module is switched off', () => {
    const on = enabledModules([journal, withComments, home], ['todo']);
    expect(journalCommentsOf(on)).toBeNull();
    expect(journalCommentsOf([journal, home])).toBeNull();
  });
});
