/**
 * "Share → Mnemora" on Android (ADR 0030): what another app sent waits here until a Journal
 * composer takes it. Kotlin copies the files into the cache and holds them (`ShareInbox.kt`); the
 * page asks once when it starts (a cold start) and whenever Kotlin says a share arrived (the app
 * was running). A share always lands in the Journal composer, unsaved.
 */

import { ATTACHMENT_MAX_BYTES } from '../ipc/bindings';
import type { FileSource } from './adapter';
import { androidBridge, sourcesOf } from './android';

/** Text and files a share carried. */
export interface Shared {
  text: string;
  files: FileSource[];
}

class ShareInbox {
  /** A share nobody has taken yet. */
  item = $state<Shared | null>(null);

  /** Adds a share; one still waiting keeps its files and text. */
  put(shared: Shared): void {
    const held = this.item;
    this.item = held
      ? {
          text: [held.text, shared.text].filter(Boolean).join('\n'),
          files: [...held.files, ...shared.files],
        }
      : shared;
  }

  /** Hands the waiting share over, once. */
  take(): Shared | null {
    const shared = this.item;
    this.item = null;
    return shared;
  }
}

export const shareInbox = new ShareInbox();

/** Reads Kotlin's JSON for a share, or null when it is empty or unreadable. */
export function parseShare(raw: string): Shared | null {
  if (!raw) return null;
  try {
    const json = JSON.parse(raw) as { text?: string; files?: unknown[] };
    return { text: json.text ?? '', files: sourcesOf(JSON.stringify(json.files ?? [])) };
  } catch {
    return null;
  }
}

/** Where a share goes: the Journal, on Today, with the composer focused. */
export interface ShareDeps {
  take: () => string;
  open: () => void;
  inbox: Pick<ShareInbox, 'put'>;
}

/** One look at Kotlin's inbox: whatever is there is handed to the Journal. */
export function collectShare(deps: ShareDeps): boolean {
  const shared = parseShare(deps.take());
  if (!shared) return false;
  deps.inbox.put(shared);
  deps.open();
  return true;
}

/**
 * Listens for shares and collects the one that started the app. Returns what stops it; does
 * nothing off Android. `open` is given so the shell decides how to reach the Journal.
 */
export function startShareBridge(open: () => void): () => void {
  const bridge = androidBridge();
  if (!bridge) return () => {};
  const deps = { take: () => bridge.takeShare(ATTACHMENT_MAX_BYTES), open, inbox: shareInbox };
  // Kotlin holds shares in a queue: take every one that is waiting.
  const look = () => {
    while (collectShare(deps)) {
      // each pass hands one share to the Journal
    }
  };
  // Listening first, then asking: a share that lands in between is seen by one of the two.
  window.addEventListener('mnemora-share', look);
  look();
  return () => window.removeEventListener('mnemora-share', look);
}
