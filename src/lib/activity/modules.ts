import type { Component } from 'svelte';
import type { ItemRef } from '../ipc/bindings';
import type { ModuleManifest } from '../router';

type Icon = Component<{ class?: string }>;

/** What Activity reads of a Module's manifest: its name, hue, icon, kind glyphs and Restore. */
export type ActivityModule = Pick<ModuleManifest, 'id' | 'name' | 'accentVar' | 'icon'> &
  Pick<ModuleManifest, 'activityKinds' | 'activityRestore'>;

/** The neutral hue of a Module that is not known (or has none): Settings'. */
export const NEUTRAL_HUE = '--hue-settings';

let known: readonly ActivityModule[] = [];

/**
 * The shell hands over the registered Modules once (`shell/registry.ts`), so `src/lib` never imports
 * `src/modules` and a new Module needs no edit here (ADR 0002).
 */
export function provideActivityModules(modules: readonly ActivityModule[]): void {
  known = modules;
}

const find = (id: string) => known.find((m) => m.id === id);

/** What a Module is called: its manifest's name, or its id capitalised when it is not known. */
export function moduleName(id: string): string {
  return find(id)?.name ?? `${id.slice(0, 1).toUpperCase()}${id.slice(1)}`;
}

/** The hue token (`--hue-todo`) of a Module's rows. */
export const moduleHue = (id: string): string => find(id)?.accentVar ?? NEUTRAL_HUE;

/** The icon of a Module's own tile; `undefined` when it is not known. */
export const moduleTile = (id: string): Icon | undefined => find(id)?.icon;

/** The glyph a Module declared for a kind: the row's own Module first, then any Module that names it. */
export function declaredKindIcon(module: string, kind: string): Icon | undefined {
  return (
    find(module)?.activityKinds?.[kind] ??
    known.find((m) => m.activityKinds?.[kind])?.activityKinds?.[kind]
  );
}

/** Restores a deleted item through its Module's own command; `null` when that Module cannot restore this entity. */
export function restorerOf(item: ItemRef): (() => Promise<void>) | null {
  const restore = find(item.module)?.activityRestore;
  if (!restore?.entities.includes(item.entity)) return null;
  return () => restore.run(item);
}
