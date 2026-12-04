import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { ModuleManifest } from './manifest';

const navigate = vi.fn(() => Promise.resolve());
vi.mock('sv-router', () => ({
  createRouter: () => ({
    navigate,
    p: (path: string) => path,
    isActive: () => false,
    route: { pathname: '/' },
  }),
}));

const { createAppRouter } = await import('./create');

const manifests: ModuleManifest[] = [];

const replaceState = vi.fn();

function landOn(pathname: string, search: string) {
  vi.stubGlobal('window', {
    location: { pathname, search },
    history: { state: { _routerIndex: 0 }, replaceState },
    matchMedia: () => ({ matches: false }),
  });
  vi.stubGlobal('document', { documentElement: { dataset: {} } });
}

describe('createAppRouter', () => {
  beforeEach(() => {
    navigate.mockClear();
    replaceState.mockClear();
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
});
