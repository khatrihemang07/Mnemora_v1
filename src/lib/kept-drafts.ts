/**
 * Drafts live in `localStorage`, which the screen reads at once, and are copied to a file as they
 * are written: the webview commits its storage about half a second late, so quitting right after
 * typing would lose the end. At start the file (the newer of the two) is put back.
 */
import { commands } from './ipc/bindings';

type Storing = Pick<Storage, 'getItem' | 'setItem' | 'removeItem'>;
type Listing = Pick<Storage, 'length' | 'key' | 'setItem' | 'removeItem'>;

/** What marks a `localStorage` key as a draft's. */
const DRAFT = '.draft.';

/** `storage`, with every write and removal handed to `keep` too, even when the storage fails. */
export function keptStorage(
  storage: Storing,
  keep: (key: string, draft: string | null) => void,
): Storing {
  return {
    getItem: (key) => storage.getItem(key),
    setItem: (key, value) => {
      keep(key, value);
      storage.setItem(key, value);
    },
    removeItem: (key) => {
      keep(key, null);
      storage.removeItem(key);
    },
  };
}

/** Makes the drafts in `storage` what the file holds; with no file yet, they stay as they are. */
export function restoreDrafts(
  storage: Listing,
  kept: Partial<Record<string, string>> | null,
): void {
  if (!kept) return;
  const stale: string[] = [];
  for (let i = 0; i < storage.length; i++) {
    const key = storage.key(i);
    if (key?.includes(DRAFT) && kept[key] === undefined) stale.push(key);
  }
  for (const key of stale) storage.removeItem(key);
  for (const [key, draft] of Object.entries(kept)) {
    if (draft !== undefined) storage.setItem(key, draft);
  }
}

/** The app's storage for drafts. `localStorage` is reached lazily, so importing needs no window. */
export const draftStorage = keptStorage(
  {
    getItem: (k) => localStorage.getItem(k),
    setItem: (k, v) => localStorage.setItem(k, v),
    removeItem: (k) => localStorage.removeItem(k),
  },
  // A file that cannot be written leaves the draft in `localStorage`, as before.
  (key, draft) => void commands.draftKeep(key, draft).catch(() => {}),
);

/** Run once before the app is drawn. A failure only leaves `localStorage` as it was. */
export async function loadKeptDrafts(): Promise<void> {
  try {
    restoreDrafts(localStorage, await commands.draftsRead());
  } catch {
    // Nothing to do: the app starts with what `localStorage` holds.
  }
}
