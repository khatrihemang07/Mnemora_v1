/**
 * The Android version of the Adapter: the Photo Picker, Camera and file picker, the clipboard, and
 * opening, copying, sharing and saving a stored file all run in Kotlin (`MnemoraAttachments`, in
 * `AttachmentWebBridge.kt`), the same way the app already reaches the system bars. A call that
 * needs a screen answers later through `window.__mnemoraAttachResult`. Chosen files come back as
 * copies in the app cache (`FileSource` paths) that Rust imports; `discardPicked` deletes the copy
 * once that is done. A stored file is named to Kotlin by its hash only: Kotlin finds it in the
 * attachments folder itself, so the page can never ask it to hand out any other file.
 */
import { ATTACHMENT_MAX_BYTES } from '../ipc/bindings';
import type { Adapter, FileSource } from './adapter';

/** The Kotlin side, as `addJavascriptInterface` shows it. */
export interface AttachmentsBridge {
  pick(id: number, kind: string, limit: number): void;
  readClipboard(id: number, limit: number): void;
  open(id: number, sha: string, name: string, mime: string): void;
  copy(id: number, sha: string, name: string, mime: string): void;
  share(id: number, sha: string, name: string, mime: string): void;
  save(id: number, sha: string, name: string, mime: string): void;
  takeShare(limit: number): string;
  discard(path: string): void;
}

declare global {
  interface Window {
    MnemoraAttachments?: AttachmentsBridge;
    __mnemoraAttachResult?: (id: number, text: string) => void;
  }
}

/** What Kotlin says when the person closed "Save to…" without choosing: not a failure. */
const CANCELLED = 'cancelled';

interface Answer {
  ok: boolean;
  data: string;
  /** Why an ok answer holds nothing, when Kotlin knows: `unreadable` for clipboard files it could not copy. */
  reason?: string;
}

const waiting = new Map<number, (answer: Answer) => void>();
let lastId = 0;

/** Delivers an answer from Kotlin to the call that asked. */
function deliver(id: number, text: string): void {
  const resolve = waiting.get(id);
  if (!resolve) return;
  waiting.delete(id);
  try {
    resolve(JSON.parse(text) as Answer);
  } catch {
    resolve({ ok: false, data: 'Unreadable answer' });
  }
}

/** Starts a call that answers later: `start` is given the id Kotlin must answer with. */
function ask(start: (id: number) => void): Promise<Answer> {
  return new Promise((resolve) => {
    const id = ++lastId;
    waiting.set(id, resolve);
    start(id);
  });
}

/** Lets Kotlin answer: it calls `window.__mnemoraAttachResult(id, json)`. */
function installReceiver(): void {
  if (globalThis.window) globalThis.window.__mnemoraAttachResult = deliver;
}

/** The bridge when this page is the Android app, else undefined. */
export const androidBridge = (): AttachmentsBridge | undefined => {
  const bridge = globalThis.window?.MnemoraAttachments;
  if (bridge) installReceiver();
  return bridge;
};

interface PickedJson {
  path: string;
  name: string;
  size: number;
}

/** What Kotlin picked, as sources Rust can import. A file over 25 MB has no path: its size alone fails it. */
export function sourcesOf(json: string): FileSource[] {
  try {
    return (JSON.parse(json) as PickedJson[]).map((f) => ({
      kind: 'path',
      path: f.path,
      name: f.name,
      size: f.size,
    }));
  } catch {
    return [];
  }
}

/** The page-visible half of a stored file: where it is, its name and its type. */
export interface StoredRef {
  sha256: string;
  name: string;
  mime: string;
}

/**
 * The Android adapter over `bridge`. Kotlin finds the stored file by its hash and makes the named
 * copy the other apps are given; it answers an error when the file is not on the phone.
 */
export function createAndroidAdapter(web: Adapter, bridge: AttachmentsBridge): Adapter {
  installReceiver();
  const run = async (
    file: StoredRef,
    call: (id: number, sha: string) => void,
    failure: string,
  ): Promise<boolean> => {
    const answer = await ask((id) => call(id, file.sha256));
    if (answer.ok) return true;
    if (answer.data === CANCELLED) return false;
    throw new Error(answer.data || failure);
  };
  return {
    ...web,
    async pickFiles(kind) {
      const answer = await ask((id) => bridge.pick(id, kind, ATTACHMENT_MAX_BYTES));
      return answer.ok ? sourcesOf(answer.data) : [];
    },
    async readClipboardFiles() {
      const answer = await ask((id) => bridge.readClipboard(id, ATTACHMENT_MAX_BYTES));
      if (!answer.ok) return { files: [] };
      const files = sourcesOf(answer.data);
      return answer.reason === 'unreadable' && files.length === 0
        ? { files, reason: 'unreadable' }
        : { files };
    },
    async copyAttachment(file) {
      await run(file, (id, sha) => bridge.copy(id, sha, file.name, file.mime), "Couldn't copy");
    },
    async openAttachment(file) {
      await run(file, (id, sha) => bridge.open(id, sha, file.name, file.mime), "Couldn't open");
    },
    async saveAttachment(file) {
      await run(file, (id, sha) => bridge.save(id, sha, file.name, file.mime), "Couldn't save");
    },
    async shareAttachment(file) {
      await run(file, (id, sha) => bridge.share(id, sha, file.name, file.mime), "Couldn't share");
    },
    discardPicked(path) {
      if (path) bridge.discard(path);
    },
  };
}
