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

function landOn(pathname: string, search: string) {
  vi.stubGlobal('window', {
    location: { pathname, search },
    matchMedia: () => ({ matches: false }),
  });
  vi.stubGlobal('document', { documentElement: { dataset: {} } });
}

describe('createAppRouter', () => {
  beforeEach(() => navigate.mockClear());
  afterEach(() => vi.unstubAllGlobals());

  it('lands a moved address on its new one at start-up, query kept, replacing the entry', async () => {
    landOn('/sync/activity', '?paired=2');
    createAppRouter(manifests);
    await Promise.resolve();
    expect(navigate).toHaveBeenCalledWith('/sync/log', { search: 'paired=2', replace: true });
  });

  it('leaves an address that did not move alone', async () => {
    landOn('/activity', '?x=1');
    createAppRouter(manifests);
    await Promise.resolve();
    expect(navigate).not.toHaveBeenCalled();
  });

  it('redirects a moved address on every navigation', async () => {
    landOn('/', '');
    const router = createAppRouter(manifests);
    await router.navigate('/sync/activity?paired=2');
    expect(navigate).toHaveBeenCalledWith('/sync/log', { search: 'paired=2', replace: false });
  });
});
