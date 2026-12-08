import type { AndroidBridge } from './theme/system-bars';

/** A light tick: long enough to feel on a phone, short enough to read as a click. */
export const TICK_MS = 12;

/**
 * A light haptic tick. On Android the native shell plays it (`MnemoraAndroid.tick`, a view haptic
 * that still plays with the ringer on silent); the WebView's own `navigator.vibrate` is dropped
 * there by Chromium when the ringer is silent, so it is only the fallback elsewhere. Anywhere both
 * are missing or refused it does nothing.
 */
export function lightTick(
  nav: Pick<Navigator, 'vibrate'> | undefined = globalThis.navigator,
  bridge: AndroidBridge | undefined = globalThis.window?.MnemoraAndroid,
): void {
  try {
    if (typeof bridge?.tick === 'function') bridge.tick();
    else nav?.vibrate?.(TICK_MS);
  } catch {
    // A haptic is never worth an error.
  }
}
