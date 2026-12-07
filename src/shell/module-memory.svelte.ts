import type { NavEntry, RoutePath } from '../lib/router';
import { matchRoute } from '../lib/router/page-cache';
import {
  type RouteMemory,
  recordRoute,
  recordScroll,
  resumePath,
  type ScrollMemory,
  scrollFor,
} from './module-memory';
import { activeModuleId } from './phone-tabs';

/**
 * Where each Module was last, for this session: its path (and the query a Module asks to keep)
 * and its scroll position. A swipe or a tab tap back to a Module returns there.
 */
class ModuleMemory {
  routes = $state.raw<RouteMemory>({});
  #scroll: ScrollMemory = {};

  record(
    moduleId: string | undefined,
    pathname: string,
    search: string,
    resume: readonly string[],
  ) {
    const next = recordRoute(this.routes, moduleId, pathname, search, resume);
    if (next !== this.routes) this.routes = next;
  }

  /** Where `entry`'s Module resumes: its remembered page, or its root. */
  resume(entry: NavEntry): RoutePath {
    return resumePath(
      this.routes,
      entry.id,
      entry.path,
      (pathname) => matchRoute(pathname) !== null && activeModuleId(pathname, [entry]) === entry.id,
    ) as RoutePath;
  }

  saveScroll(moduleId: string, key: string, top: number) {
    this.#scroll = recordScroll(this.#scroll, moduleId, key, top);
  }

  scrollFor(moduleId: string, key: string): number | null {
    return scrollFor(this.#scroll, moduleId, key);
  }
}

export const moduleMemory = new ModuleMemory();
