import { createRouter, type Routes, searchParams } from 'sv-router';
import type { Component } from 'svelte';
import type { ModuleManifest, RoutePath } from './manifest';
import { loadPage, registerRoutes } from './page-cache';
import { isWithin, splitPath } from './path';
import { redirectedPath } from './redirects';
import { buildRoutes } from './routes';
import { withViewTransition } from './view-transition';

/**
 * What sv-router renders for every route: nothing. Pages are drawn by `PageView` from the page
 * cache, so the Module pager can hold two of them side by side. (A plain function: sv-router only
 * treats a function as a lazy import when its source reads `() => import(...)`.)
 */
const stubPage = (() => {}) as unknown as Component;

/**
 * Wraps sv-router (history mode). Routes come from Module manifests, so paths are plain
 * `RoutePath` strings validated at registration instead of a generated union.
 */
export function createAppRouter(manifests: ModuleManifest[]) {
  const table = buildRoutes(manifests);
  registerRoutes(table);
  // sv-router awaits `beforeLoad` before it changes location, so a page is in the cache by the
  // time anything reads the new pathname; its own routes are stubs.
  const stubs = Object.fromEntries(Object.keys(table).map((path) => [path, stubPage]));
  const routes = {
    ...stubs,
    hooks: {
      beforeLoad: async ({ pathname }: { pathname: string }) => {
        await loadPage(pathname);
      },
    },
  };
  // sv-router's generated path types can't know our runtime table, so use its string form.
  const router = createRouter(routes as unknown as Routes) as unknown as {
    navigate(path: string, options?: { search?: string; replace?: boolean }): Promise<unknown>;
    p(path: string): string;
    isActive(path: string): boolean;
    route: { pathname: string };
  };
  // An address typed, bookmarked or reloaded from before a move lands on its new one, replacing
  // the old entry so Back does not return to it. The address is rewritten in place, before the
  // router reads it: `<Router>` starts its own navigation to the address it finds on mount, and a
  // `router.navigate` racing it aborts that one and then awaits itself ("Chaining cycle").
  const landed = redirectedPath(`${window.location.pathname}${window.location.search}`);
  if (landed) {
    const state = window.history.state;
    // The library read its query from the address when it loaded: the old one. A page that mounts
    // before its first navigation settles would read that, so bring it to the new address too.
    const target = new URLSearchParams(splitPath(landed).search);
    for (const key of [...searchParams.keys()]) {
      if (!target.has(key)) searchParams.delete(key, undefined, { replace: true });
    }
    for (const [key, value] of target) searchParams.set(key, value, { replace: true });
    window.history.replaceState(state, '', landed);
  }
  return {
    // A path may carry a query (`/todo?task=‹id›`). Landing on the page already open with a query
    // swaps the history entry instead of adding one, so Back does not walk through a no-op.
    // `instant` skips the View Transition: a pager commit has just slid the page in itself.
    navigate: (path: RoutePath, options?: { replace?: boolean; instant?: boolean }) => {
      const { pathname, search } = splitPath(redirectedPath(path) ?? path);
      const here = router.route.pathname === pathname;
      if (here && !search) return Promise.resolve();
      const replace = here || options?.replace === true;
      const go = () =>
        router.navigate(pathname, search || replace ? { search, replace } : undefined);
      return options?.instant ? go() : withViewTransition(go);
    },
    href: (path: RoutePath) => router.p(path),
    isActive: (path: RoutePath) => router.isActive(path),
    // On the path or one of its sub-pages (`/sync` while `/sync/log` is open).
    isWithin: (path: RoutePath) => isWithin(router.route.pathname, path),
    get pathname() {
      return router.route.pathname;
    },
    /** The current query without its `?`, reactive. */
    get search() {
      return searchParams.toString();
    },
  };
}
