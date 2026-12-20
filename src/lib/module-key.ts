/**
 * Module keys (ADR 0011, amendment 2026-12-20): ⌥+letter jumps to a Module from anywhere, even
 * while typing, and ⌘, (Ctrl+, elsewhere) opens Settings. They match the physical key (`code`),
 * because ⌥+letter types a different character on a Mac (⌥H is ˙).
 */

/** The parts of a key event the rule reads. */
export interface ModuleKeyEvent {
  code: string;
  /** Read only when `code` is empty, as Android's WebView leaves it for some keyboards. */
  key?: string;
  metaKey: boolean;
  ctrlKey: boolean;
  altKey: boolean;
  shiftKey: boolean;
  repeat?: boolean;
  isComposing?: boolean;
}

/** The shape a Module's claim has, as far as matching goes. */
export interface ModuleKeyClaim {
  /** A single letter, or `,`. */
  key: string;
  /** `alt` (default): Option on a Mac. `primary`: Cmd on a Mac, Ctrl elsewhere. */
  mod?: 'alt' | 'primary';
}

const CODES: Record<string, string> = { ',': 'Comma' };

/** The `KeyboardEvent.code` of a claim's key: `h` is `KeyH`. */
export const codeFor = (key: string): string => CODES[key] ?? `Key${key.toUpperCase()}`;

/** Whether `e` is exactly this claim's chord: its key with its modifier alone, not held down, not IME. */
export function moduleKeyMatches(e: ModuleKeyEvent, claim: ModuleKeyClaim, mac: boolean): boolean {
  // No `code` (Android WebView): the character is safe to use there, as Alt does not change it.
  const same = e.code ? e.code === codeFor(claim.key) : e.key?.toLowerCase() === claim.key;
  if (e.repeat || e.isComposing || !same || e.shiftKey) return false;
  if (claim.mod === 'primary') {
    return (mac ? e.metaKey && !e.ctrlKey : e.ctrlKey && !e.metaKey) && !e.altKey;
  }
  return e.altKey && !e.metaKey && !e.ctrlKey;
}

/** The hint for a claim: "⌥H" on a Mac, "Alt+H" elsewhere; "⌘," / "Ctrl+,". */
export function keyLabel(claim: ModuleKeyClaim, mac: boolean): string {
  const k = claim.key.toUpperCase();
  if (claim.mod === 'primary') return mac ? `⌘${k}` : `Ctrl+${k}`;
  return mac ? `⌥${k}` : `Alt+${k}`;
}
