import { describe, expect, it } from 'vitest';
import { activeModuleId, moduleWalk } from '../../shell/phone-tabs';
import type { ModuleManifest } from './manifest';
import { buildRoutes, navEntries } from './routes';

const comp = async () => ({ default: (() => {}) as never });
const manifest = (id: string, order: number, paths: `/${string}`[]): ModuleManifest => ({
  id,
  name: id,
  icon: {} as never,
  accentVar: `--color-${id}`,
  routes: paths.map((path) => ({ path, component: comp })),
  nav: { order },
});

describe('buildRoutes', () => {
  it('flattens every Module route into one map', () => {
    const routes = buildRoutes([
      manifest('home', 1, ['/']),
      manifest('settings', 9, ['/settings']),
    ]);
    expect(Object.keys(routes).sort()).toEqual(['/', '/settings']);
    expect(routes['/']).toBe(comp);
  });
  it('rejects two Modules claiming one path', () => {
    expect(() => buildRoutes([manifest('a', 1, ['/x']), manifest('b', 2, ['/x'])])).toThrow(/\/x/);
  });
});

describe('navEntries', () => {
  it('sorts by nav order and links to the first route', () => {
    const out = navEntries([manifest('settings', 9, ['/settings']), manifest('home', 1, ['/'])]);
    expect(out.map((e) => [e.id, e.path])).toEqual([
      ['home', '/'],
      ['settings', '/settings'],
    ]);
  });
});

describe('a Module with more than one nav entry', () => {
  const ai: ModuleManifest = {
    ...manifest('ai', 40, ['/ai', '/ai/reflections']),
    resumeParams: ['conversation'],
    extraNav: [
      {
        id: 'ai-reflections',
        label: 'Reflections',
        icon: {} as never,
        path: '/ai/reflections',
        order: 35,
        resumeParams: ['kind', 'date'],
      },
    ],
  };
  const all = [ai, manifest('todo', 30, ['/todo']), manifest('sync', 90, ['/sync'])];

  it('lists each entry as its own stop, sorted by its own order', () => {
    expect(navEntries(all).map((e) => [e.id, e.path])).toEqual([
      ['todo', '/todo'],
      ['ai-reflections', '/ai/reflections'],
      ['ai', '/ai'],
      ['sync', '/sync'],
    ]);
  });
  it('gives an extra entry its own label, icon and resume parameters, and the Module as owner', () => {
    const [, reflections, primary] = navEntries(all);
    expect(reflections).toMatchObject({
      name: 'Reflections',
      resumeParams: ['kind', 'date'],
      primary: false,
      manifest: ai,
    });
    expect(primary).toMatchObject({ name: 'ai', resumeParams: ['conversation'], primary: true });
  });
  it('walks Reflections right before AI', () => {
    const ids = navEntries(all).map((e) => e.id);
    expect(moduleWalk([], ids)).toEqual(['todo', 'ai-reflections', 'ai', 'sync']);
  });
  it('keeps the two entries from lighting each other', () => {
    const entries = navEntries(all);
    expect(activeModuleId('/ai/reflections', entries)).toBe('ai-reflections');
    expect(activeModuleId('/ai', entries)).toBe('ai');
  });
  it('offers no extra entry when the Module is off', () => {
    expect(navEntries([manifest('todo', 30, ['/todo'])]).map((e) => e.id)).toEqual(['todo']);
  });
});
