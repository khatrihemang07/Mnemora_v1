import { keyLabel, type ModuleKeyEvent, moduleKeyMatches } from '../lib/module-key';
import type {
  BareKey,
  HomeCardLoader,
  JournalCommentsContribution,
  ModuleContext,
  ModuleKey,
  ModuleManifest,
  RoutePath,
  TopBarActionLoader,
} from '../lib/router';
import { activeModuleId } from './phone-tabs';

const byOrder = (a: ModuleManifest, b: ModuleManifest) => a.nav.order - b.nav.order;

/**
 * A Module is on when it is on by default and not listed as disabled, or off by default and listed
 * as opted in (`optedIn` holds the Preference's list plus any Module whose switch is a Device
 * setting and on); required Modules ignore both lists.
 */
export function enabledModules(
  manifests: ModuleManifest[],
  disabled: string[],
  optedIn: string[] = [],
): ModuleManifest[] {
  return manifests.filter(
    (m) =>
      m.required ||
      (m.defaultEnabled === false ? optedIn.includes(m.id) : !disabled.includes(m.id)),
  );
}

/** The new opted-in list after switching a default-off Module on or off. */
export function setOptedIn(optedIn: string[], id: string, on: boolean): string[] {
  const rest = optedIn.filter((d) => d !== id);
  return on ? [...rest, id] : rest;
}

/** The new disabled list after switching one Module on or off. */
export function setModuleEnabled(disabled: string[], id: string, on: boolean): string[] {
  const rest = disabled.filter((d) => d !== id);
  return on ? rest : [...rest, id];
}

/**
 * The bare key `key` is owned by the first enabled Module that claims it and whose `when` holds
 * (a key can be claimed by several Modules, one per page). `previous` is the bare key pressed just
 * before, when that was recent: a chord (`after`) matches only right after its first key, and a
 * single key has no `after`.
 */
export function bareKeyFor(
  enabled: ModuleManifest[],
  key: string,
  ctx: ModuleContext,
  previous: string | null = null,
): BareKey | null {
  const wanted = key.toLowerCase();
  for (const m of [...enabled].sort(byOrder)) {
    const hit = m.bareKeys?.find(
      (k) =>
        k.key.toLowerCase() === wanted &&
        (k.after === undefined || k.after.toLowerCase() === previous) &&
        (k.when?.(ctx) ?? true),
    );
    if (hit) return hit;
  }
  return null;
}

/** The Module key `e` presses: the first enabled Module (by nav order) whose claim matches and holds. */
export function moduleKeyFor(
  enabled: ModuleManifest[],
  e: ModuleKeyEvent,
  ctx: ModuleContext,
  mac: boolean,
): ModuleKey | null {
  for (const m of [...enabled].sort(byOrder)) {
    const hit = m.moduleKeys?.find((k) => moduleKeyMatches(e, k, mac) && (k.when?.(ctx) ?? true));
    if (hit) return hit;
  }
  return null;
}

/** The hint ("⌥H") of the Module key that goes to nav entry `navId`, if an enabled Module has one. */
export function moduleKeyLabelFor(
  enabled: ModuleManifest[],
  navId: string,
  mac: boolean,
): string | undefined {
  for (const m of [...enabled].sort(byOrder)) {
    const hit = m.moduleKeys?.find((k) => k.navId === navId);
    if (hit) return keyLabel(hit, mac);
  }
  return undefined;
}

/** The enabled Modules that mount an always-on overlay, in nav order. */
export const overlayModules = (enabled: ModuleManifest[]) =>
  [...enabled].sort(byOrder).filter((m) => m.overlay);

/** Home cards of the enabled Modules, in nav order; a Module with `homeCardFirst` comes before the rest. */
export function homeCards(enabled: ModuleManifest[]): { id: string; load: HomeCardLoader }[] {
  const withCard = [...enabled].sort(byOrder).filter((m) => m.homeCard);
  return [
    ...withCard.filter((m) => m.homeCardFirst),
    ...withCard.filter((m) => !m.homeCardFirst),
  ].map((m) => ({ id: m.id, load: m.homeCard as HomeCardLoader }));
}

/**
 * The top-bar buttons the enabled Modules offer to other Modules' pages (`topBarAction`), in nav
 * order. The Module whose own page is showing is left out, unless it sets `topBarActionOnOwnPage`.
 */
export function topBarActions(
  enabled: ModuleManifest[],
  pathname: string,
): { id: string; load: TopBarActionLoader }[] {
  const owner = activeModuleId(
    pathname,
    enabled.flatMap((m) => m.routes.map((r) => ({ id: m.id, path: r.path }))),
  );
  return [...enabled]
    .sort(byOrder)
    .flatMap((m) =>
      m.topBarAction && (m.id !== owner || m.topBarActionOnOwnPage)
        ? [{ id: m.id, load: m.topBarAction }]
        : [],
    );
}

/**
 * What the Journal shows of the enabled Modules: the Comments of the first enabled Module that
 * offers them. A Module that is off contributes nothing, so its Comments vanish with it.
 */
export function journalCommentsOf(enabled: ModuleManifest[]): JournalCommentsContribution | null {
  return enabled.find((m) => m.journalComments)?.journalComments ?? null;
}

/** Settings sections the enabled Modules add after the core ones. */
export function moduleSettingsSections(enabled: ModuleManifest[]) {
  return [...enabled]
    .sort(byOrder)
    .flatMap((m) => (m.settingsSection ? [{ id: m.id, ...m.settingsSection }] : []));
}

/** Where to go instead when the current route belongs to a disabled Module; null if it's fine. */
export function redirectForDisabled(
  pathname: string,
  all: ModuleManifest[],
  enabled: ModuleManifest[],
): RoutePath | null {
  const entries = all.flatMap((m) => m.routes.map((r) => ({ id: m.id, path: r.path })));
  const owner = activeModuleId(pathname, entries);
  return owner && !enabled.some((m) => m.id === owner) ? '/' : null;
}
