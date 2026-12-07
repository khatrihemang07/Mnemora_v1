import type { Component } from 'svelte';
import type { RouteLoader } from './manifest';

/**
 * The pages the router has loaded, one component per route. The router keeps only the current
 * page, but the Module pager needs a neighbour's page beside it, so pages are resolved here from
 * the same route table (and the router's own loaders fill it, so a page is fetched once).
 */
let table: Record<string, RouteLoader> = {};
const loaded = new Map<string, Component>();
const loading = new Map<string, Promise<Component | null>>();

export interface RouteMatch {
  /** The route's own path, `:param` segments included. */
  path: string;
  params: Record<string, string>;
}

/** Sets the route table and forgets everything loaded from an earlier one. */
export function registerRoutes(routes: Record<string, RouteLoader>): void {
  table = routes;
  loaded.clear();
  loading.clear();
}

const segments = (path: string): string[] => path.replace(/\/+$/, '').split('/').slice(1);

/** The route `pathname` belongs to: static segments beat `:param` ones, and the more static, the better. */
export function matchRoute(pathname: string): RouteMatch | null {
  const parts = segments(pathname);
  let best: (RouteMatch & { score: number }) | null = null;
  for (const path of Object.keys(table)) {
    const own = segments(path);
    if (own.length !== parts.length) continue;
    const params: Record<string, string> = {};
    let score = 0;
    let fits = true;
    for (const [i, seg] of own.entries()) {
      const part = parts[i] ?? '';
      if (seg.startsWith(':')) {
        try {
          params[seg.slice(1)] = decodeURIComponent(part);
        } catch {
          fits = false;
        }
      } else if (seg.toLowerCase() === part.toLowerCase()) score++;
      else fits = false;
      if (!fits) break;
    }
    if (fits && (!best || score > best.score)) best = { path, params, score };
  }
  return best && { path: best.path, params: best.params };
}

/** The page for `pathname` if it has loaded already. */
export function cachedPage(pathname: string): Component | null {
  const match = matchRoute(pathname);
  return (match && loaded.get(match.path)) ?? null;
}

/** Loads the page for `pathname` (once); null when no route matches or the loader fails (it is tried again next time). */
export function loadPage(pathname: string): Promise<Component | null> {
  const match = matchRoute(pathname);
  const loader = match && table[match.path];
  if (!match || !loader) return Promise.resolve(null);
  const have = loaded.get(match.path);
  if (have) return Promise.resolve(have);
  let pending = loading.get(match.path);
  if (!pending) {
    pending = loader().then(
      (m) => {
        loaded.set(match.path, m.default);
        loading.delete(match.path);
        return m.default;
      },
      () => {
        loading.delete(match.path);
        return null;
      },
    );
    loading.set(match.path, pending);
  }
  return pending;
}
