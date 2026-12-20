import { commands } from './bindings';

const MAX_KEPT = 5;
const recent: { at: string; message: string }[] = [];

/** Last few UI errors, for "Copy diagnostics". */
export const recentUiErrors = () => [...recent];

/** The browser's own note that a ResizeObserver delivered late: nothing broke, so it is not an error. */
export const isBenignResizeError = (message: string): boolean =>
  /^ResizeObserver loop (completed with undelivered notifications|limit exceeded)/.test(message);

function report(message: string, stack: string | null) {
  recent.push({ at: new Date().toISOString(), message });
  if (recent.length > MAX_KEPT) recent.shift();
  // Never let reporting itself raise another unhandled error.
  void commands.logUiError(message, stack).catch(() => {});
}

export function installGlobalErrorHandlers() {
  window.addEventListener('error', (e) => {
    if (isBenignResizeError(e.message)) {
      e.stopImmediatePropagation();
      return;
    }
    report(e.message, e.error instanceof Error ? (e.error.stack ?? null) : null);
  });
  window.addEventListener('unhandledrejection', (e) => {
    const r = e.reason;
    report(
      r instanceof Error ? r.message : String(r),
      r instanceof Error ? (r.stack ?? null) : null,
    );
  });
}
