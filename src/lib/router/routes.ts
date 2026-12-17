import type { ModuleManifest, RouteLoader, RoutePath } from './manifest';

/** Flattens Module manifests into the route table; two Modules can't claim one path. */
export function buildRoutes(manifests: ModuleManifest[]): Record<RoutePath, RouteLoader> {
  const routes: Record<string, RouteLoader> = {};
  for (const m of manifests) {
    for (const r of m.routes) {
      if (r.path in routes) throw new Error(`Route ${r.path} is registered twice (${m.id})`);
      routes[r.path] = r.component;
    }
  }
  return routes;
}

/** One stop in the nav: a Module's own entry, or one of its `extraNav`. */
export interface NavEntry {
  /** The Module's id for its own entry, the extra entry's id otherwise. */
  id: string;
  path: RoutePath;
  name: string;
  icon: ModuleManifest['icon'];
  accentVar: string;
  resumeParams: string[];
  /** The Module that owns the entry (badge, phone tab actions, placement). */
  manifest: ModuleManifest;
  /** The Module's own entry: only it shows the Module's badge and runs its phone tab actions. */
  primary: boolean;
}

/** Nav entries in display order, each linking to the Module's first route (or the extra entry's path). */
export function navEntries(manifests: ModuleManifest[]): NavEntry[] {
  const entries = manifests.flatMap((m): { order: number; entry: NavEntry }[] => {
    const first = m.routes[0];
    if (!first) return [];
    const own: NavEntry = {
      id: m.id,
      path: first.path,
      name: m.name,
      icon: m.icon,
      accentVar: m.accentVar,
      resumeParams: m.resumeParams ?? [],
      manifest: m,
      primary: true,
    };
    const extra = (m.extraNav ?? []).map((x) => ({
      order: x.order,
      entry: {
        id: x.id,
        path: x.path,
        name: x.label,
        icon: x.icon,
        accentVar: m.accentVar,
        resumeParams: x.resumeParams ?? [],
        manifest: m,
        primary: false,
      },
    }));
    return [{ order: m.nav.order, entry: own }, ...extra];
  });
  return entries.sort((a, b) => a.order - b.order).map((e) => e.entry);
}
