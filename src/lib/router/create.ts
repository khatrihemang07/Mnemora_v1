import { createRouter, type Routes } from 'sv-router';
import type { ModuleManifest, RoutePath } from './manifest';
import { isWithin, splitPath } from './path';
import { redirectedPath } from './redirects';
import { routeSlide } from './route-slide.svelte';
import { buildRoutes } from './routes';
import { withViewTransition } from './view-transition';

/**
 * Wraps sv-router (history mode). Routes come from Module manifests, so paths are plain
 * `RoutePath` strings validated at registration instead of a generated union.
 */
export function createAppRouter(manifests: ModuleManifest[]) {
  // sv-router's generated path types can't know our runtime table, so use its string form.
  const router = createRouter(buildRoutes(manifests) as Routes) as unknown as {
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
  if (landed) window.history.replaceState(window.history.state, '', landed);
  return {
    // A path may carry a query (`/todo?task=‹id›`). Landing on the page already open with a query
    // swaps the history entry instead of adding one, so Back does not walk through a no-op.
    navigate: (path: RoutePath, options?: { replace?: boolean; slide?: 'next' | 'prev' }) => {
      const { pathname, search } = splitPath(redirectedPath(path) ?? path);
      const here = router.route.pathname === pathname;
      if (here && !search) return Promise.resolve();
      const replace = here || options?.replace === true;
      // A swiped change slides in from the swiped side (RouterOutlet); the fade transition is skipped.
      routeSlide.dir = options?.slide ?? null;
      if (options?.slide) {
        return router.navigate(pathname, search || replace ? { search, replace } : undefined);
      }
      return withViewTransition(() =>
        router.navigate(pathname, search || replace ? { search, replace } : undefined),
      );
    },
    href: (path: RoutePath) => router.p(path),
    isActive: (path: RoutePath) => router.isActive(path),
    // On the path or one of its sub-pages (`/sync` while `/sync/log` is open).
    isWithin: (path: RoutePath) => isWithin(router.route.pathname, path),
    get pathname() {
      return router.route.pathname;
    },
  };
}
