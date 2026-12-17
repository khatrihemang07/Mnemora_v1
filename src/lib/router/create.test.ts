import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { ModuleManifest } from './manifest';

const navigate = vi.fn(() => Promise.resolve());
let svRoutes: Record<string, unknown> = {};
vi.mock('sv-router', () => ({
  createRouter: (routes: Record<string, unknown>) => {
    svRoutes = routes;
    return {
      navigate,
      p: (path: string) => path,
      isActive: () => false,
      route: { pathname: '/' },
    };
  },
  // The library's query state: read once from the address when it loads (before any rewrite).
  searchParams: {
    toString: () => current.toString(),
    keys: () => current.keys(),
    set: (name: string, value: string) => current.set(name, value),
    delete: (name: string) => current.delete(name),
  },
}));
const current = new URLSearchParams('task=7');

const { createAppRouter } = await import('./create');
const { cachedPage } = await import('./page-cache');

const manifests: ModuleManifest[] = [];
const Todo = (() => {}) as never;
const withRoute = [
  {
    id: 'todo',
    routes: [{ path: '/todo', component: async () => ({ default: Todo }) }],
  },
] as unknown as ModuleManifest[];
const startViewTransition = vi.fn((update: () => Promise<void>) => ({
  finished: update().then(() => undefined),
}));

const replaceState = vi.fn();

function landOn(pathname: string, search: string) {
  vi.stubGlobal('window', {
    location: { pathname, search },
    history: { state: { _routerIndex: 0 }, replaceState },
    matchMedia: () => ({ matches: false }),
  });
  vi.stubGlobal('document', { documentElement: { dataset: {} }, startViewTransition });
}

describe('createAppRouter', () => {
  beforeEach(() => {
    navigate.mockClear();
    replaceState.mockClear();
    startViewTransition.mockClear();
  });
  afterEach(() => vi.unstubAllGlobals());

  // `<Router>` navigates to the address it finds on mount. A `router.navigate` started at boot
  // races it, the library aborts one and awaits its own promise (blank page, "Chaining cycle").
  // So the address is rewritten in place, synchronously, and no navigation is started.
  it('rewrites a moved address at start-up, query kept, replacing the entry, without navigating', async () => {
    landOn('/sync/activity', '?paired=2');
    createAppRouter(manifests);
    expect(replaceState).toHaveBeenCalledWith({ _routerIndex: 0 }, '', '/sync/log?paired=2');
    await Promise.resolve();
    expect(navigate).not.toHaveBeenCalled();
  });

  // The page reads its query from the library's state, not the address: if that still held the old
  // query a page that mounts first would read none and overwrite the landing (Reflections: an old
  // link landed on the last finished Day instead of the Day it named).
  it('brings the library\'s query to the rewritten address, so the page reads the new one', () => {
    landOn('/ai', '?tab=reflections&reflection=day:2026-12-10');
    current.set('tab', 'reflections');
    current.set('reflection', 'day:2026-12-10');
    const router = createAppRouter(manifests);
    expect(replaceState).toHaveBeenCalledWith(
      { _routerIndex: 0 },
      '',
      '/ai/reflections?kind=day&date=2026-12-10',
    );
    expect(new URLSearchParams(router.search).get('kind')).toBe('day');
    expect(new URLSearchParams(router.search).get('date')).toBe('2026-12-10');
    expect(new URLSearchParams(router.search).has('tab')).toBe(false);
    expect(new URLSearchParams(router.search).has('reflection')).toBe(false);
  });

  it('leaves an address that did not move alone', async () => {
    landOn('/activity', '?x=1');
    createAppRouter(manifests);
    await Promise.resolve();
    expect(navigate).not.toHaveBeenCalled();
    expect(replaceState).not.toHaveBeenCalled();
  });

  it('redirects a moved address on every navigation', async () => {
    landOn('/', '');
    const router = createAppRouter(manifests);
    await router.navigate('/sync/activity?paired=2');
    expect(navigate).toHaveBeenCalledWith('/sync/log', { search: 'paired=2', replace: false });
  });

  it('fades a navigation in a View Transition, but an instant one (a pager commit) skips it', async () => {
    landOn('/', '');
    const router = createAppRouter(manifests);
    await router.navigate('/todo');
    expect(startViewTransition).toHaveBeenCalledTimes(1);
    await router.navigate('/todo', { instant: true });
    expect(startViewTransition).toHaveBeenCalledTimes(1);
    expect(navigate).toHaveBeenLastCalledWith('/todo', undefined);
  });

  it('warms the page cache before the router changes location', async () => {
    landOn('/', '');
    createAppRouter(withRoute);
    expect(cachedPage('/todo')).toBeNull();
    const hooks = svRoutes.hooks as { beforeLoad: (c: { pathname: string }) => Promise<void> };
    await hooks.beforeLoad({ pathname: '/todo' });
    expect(cachedPage('/todo')).toBe(Todo);
  });

  it('gives the router stub pages, never the real ones', () => {
    landOn('/', '');
    createAppRouter(withRoute);
    expect(typeof svRoutes['/todo']).toBe('function');
    expect(svRoutes['/todo']).not.toBe(Todo);
  });

  it('reads the current query', () => {
    landOn('/', '');
    for (const key of [...current.keys()]) current.delete(key);
    current.set('task', '7');
    expect(createAppRouter(manifests).search).toBe('task=7');
  });
});
