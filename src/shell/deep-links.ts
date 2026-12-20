import { startShareBridge } from '../lib/attachments/share.svelte';
import { commands, events } from '../lib/ipc/bindings';
import { setInAppNavigator, setInternalLinkOpener } from '../lib/open-external';
import type { ModuleManifest, RoutePath } from '../lib/router';
import { requestWriteToday } from '../modules/journal/launcher.svelte';
import { modules } from './registry';
import { router } from './router';

/**
 * Where a link `mnemora://‹module›?...` goes. The host names the Module; its `openLink` hook sets
 * what the link names and returns the path. An unknown host, a Module without the hook or a link
 * that does not parse goes Home.
 */
export function routeForLink(raw: string, manifests: readonly ModuleManifest[]): RoutePath {
  let url: URL;
  try {
    url = new URL(raw);
  } catch {
    return '/';
  }
  if (url.protocol !== 'mnemora:') return '/';
  return manifests.find((m) => m.id === url.hostname)?.openLink?.(url) ?? '/';
}

interface Deps {
  take: () => Promise<string[]>;
  onOpened: (handler: () => void) => Promise<() => void>;
  /** `replace`: swap the current history entry, for the link the app was started with. */
  navigate: (path: RoutePath, replace: boolean) => void | Promise<unknown>;
  manifests: readonly ModuleManifest[];
}

/**
 * Follows the links that open the app: the ones queued before this ran (a cold start from the Todo
 * widget) and, while the app runs, each one Rust announces. Only the newest of several matters.
 * Returns the unlisten function.
 */
export async function startLinkBridge(deps: Deps): Promise<() => void> {
  const drain = async (replace: boolean) => {
    const links = await deps.take();
    const newest = links.at(-1);
    if (newest !== undefined) await deps.navigate(routeForLink(newest, deps.manifests), replace);
  };
  // Listening first, so a link that lands during the first drain is not missed.
  const unlisten = await deps.onOpened(() => void drain(false));
  // The first drain is the link the app was started with: it replaces Home in the history, so a
  // cold open has no Home entry behind it, and App waits for this before drawing anything.
  await drain(true);
  return unlisten;
}

/** The app's own wiring of `startLinkBridge`. */
export function startAppLinkBridge(): Promise<() => void> {
  // A `mnemora:` link clicked inside the app (a Reply's quote line) opens in the app, not outside.
  setInternalLinkOpener((raw) => void router.navigate(routeForLink(raw, modules)));
  setInAppNavigator((path) => void router.navigate(path as RoutePath));
  return startLinkBridge({
    take: () => commands.appTakeLinks(),
    onOpened: (handler) => events.linkOpenedEvent.listen(handler),
    navigate: (path, replace) => router.navigate(path, { replace }),
    manifests: modules,
  });
}

/**
 * "Share → Mnemora" (Android): a share always opens the Journal on Today with the composer focused
 * and the files waiting in it, unsaved. The composer takes them from the share inbox.
 */
export function startAppShareBridge(): () => void {
  return startShareBridge(() => {
    requestWriteToday();
    void router.navigate('/journal');
  });
}
