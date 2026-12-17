import { inTauriWindow } from './platform';

type InternalOpener = (url: string) => void;
let internalOpener: InternalOpener | null = null;

/** The shell registers how the app's own `mnemora:` links are followed (through the router). */
export function setInternalLinkOpener(open: InternalOpener | null): void {
  internalOpener = open;
}

type Navigator = (path: string) => void;
let navigator_: Navigator | null = null;

/** The shell registers how a path inside the app (`/ai?conversation=…`) is opened: through the router. */
export function setInAppNavigator(go: Navigator | null): void {
  navigator_ = go;
}

/** Goes to a path inside the app without reloading the page. */
export function openInApp(path: string): void {
  navigator_?.(path);
}

/** Opens a link: the app's own `mnemora:` links in the app, the rest in the system browser (a new tab in the dev browser). */
export async function openExternal(url: string): Promise<void> {
  if (/^mnemora:/i.test(url)) {
    internalOpener?.(url);
    return;
  }
  if (!inTauriWindow()) {
    window.open(url, '_blank', 'noopener,noreferrer');
    return;
  }
  const { openUrl } = await import('@tauri-apps/plugin-opener');
  await openUrl(url);
}
