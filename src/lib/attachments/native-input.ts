import { listen } from '@tauri-apps/api/event';
import { getCurrentWebview } from '@tauri-apps/api/webview';
import { commands } from '../ipc/bindings';
import { unwrap } from '../ipc/unwrap';
import { inTauriWindow, isMac, isMobileOs } from '../platform';
import { type Composer, dragScale, pastePlain, routeNativeDrag } from './dnd';
import { dropSource } from './native';

/** Sent by the app menu's Paste and Match Style (⇧⌘V); see `native_files.rs`. */
const PASTE_PLAIN_EVENT = 'native:paste-plain';

/**
 * Wires the desktop window to the composers: files dragged in from Finder (the shell reports them
 * as paths, since it takes file drops from the webview) and ⌘⇧V. Returns what undoes it; does
 * nothing in a browser or on the phone.
 */
export async function startNativeInput(): Promise<() => void> {
  if (!inTauriWindow() || isMobileOs) return () => {};
  const state: { over: Composer | null } = { over: null };
  const stopDrag = await getCurrentWebview().onDragDropEvent((e) => {
    const p = e.payload;
    const scale = dragScale(isMac, window.devicePixelRatio);
    if (p.type === 'leave') routeNativeDrag({ type: 'leave' }, scale, dropSource, state);
    else if (p.type === 'drop')
      routeNativeDrag(
        { type: 'drop', paths: p.paths, position: p.position },
        scale,
        dropSource,
        state,
      );
    else routeNativeDrag({ type: p.type, position: p.position }, scale, dropSource, state);
  });
  if (!isMac) return stopDrag;
  try {
    const stopPaste = await listen(PASTE_PLAIN_EVENT, () => {
      void pastePlain(
        () => unwrap(commands.nativePastePlain()),
        undefined,
        () => unwrap(commands.nativeClipboardText()),
      ).catch(() => {});
    });
    return () => {
      stopDrag();
      stopPaste();
    };
  } catch (error) {
    stopDrag();
    throw error;
  }
}
