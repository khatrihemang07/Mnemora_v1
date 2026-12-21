/**
 * The seam between the Attachment screens and the platform. Everything the screens need from the
 * system goes through these five functions, each with a web fallback that works in a browser (the
 * dev mock) and in the webview. Slice F2 swaps `native` for the Tauri versions (the file dialog,
 * the clipboard plugin, files copied in Finder, Share and Save); nothing else changes.
 */
import type { Attachment } from '../ipc/bindings';
import { inTauriWindow, isMac, isMobileOs, os } from '../platform';
import { androidBridge, createAndroidAdapter } from './android';
import { rememberCopy } from './last-copy';
import { createDesktopAdapter } from './native';
import { ATTACHMENTS_MIME, copiedFiles, encodePayload } from './payload';
import { attachmentUrl } from './url';

/** A file the person chose: a web File, or a path on disk that Rust imports itself (native). */
export type FileSource =
  | { kind: 'file'; file: File }
  | { kind: 'path'; path: string; name: string; size: number | null };

/**
 * What reading the clipboard as files found. `reason` is set only when the clipboard pointed at
 * files and none could be read (Android: a `content://` URI the app has no grant for), so the page
 * can say so instead of failing silently.
 */
export interface ClipboardFiles {
  files: FileSource[];
  reason?: 'unreadable';
}

/** What to ask the person for. `photos` and `camera` are the phone's Photos and Camera entries. */
export type PickKind = 'any' | 'photos' | 'camera';

export interface Adapter {
  /** Opens the system picker and returns what was chosen (empty when cancelled). */
  pickFiles(kind: PickKind): Promise<FileSource[]>;
  /** Puts one stored file on the clipboard (an image as an image, any other file as a file). */
  copyAttachment(file: Attachment): Promise<void>;
  /** Puts text on the clipboard together with the files of a whole Comment or Entry. */
  copyWithAttachments(text: string, files: Attachment[]): Promise<void>;
  /** What the clipboard holds as files (⌘⇧V and long-press Paste); text is left to the field. */
  readClipboardFiles(): Promise<ClipboardFiles>;
  /** Files the system clipboard holds as paths (copied in Finder, a screenshot), when the webview cannot see them. Desktop only. */
  readPastedPaths?(): Promise<FileSource[]>;
  /** "Save to…": asks where, then writes a copy. */
  saveAttachment(file: Attachment): Promise<void>;
  /** The phone's Share sheet. Rejects when sharing is not possible here. */
  shareAttachment(file: Attachment): Promise<void>;
  /** Opens a stored file in the system's app, where the `attachment_open` command cannot (Android). */
  openAttachment?(file: Attachment): Promise<void>;
  /**
   * Starts a native drag of the stored file out of the window (to Finder) under its own name. Does
   * nothing for a file that is not on this device. Desktop only.
   */
  dragOut?(file: Attachment): Promise<void>;
  /** Deletes the cache copy of a picked file once it is imported (Android hands files over as copies). */
  discardPicked?(path: string): void;
}

async function fileOf(file: Attachment): Promise<File> {
  const res = await fetch(attachmentUrl(file.sha256));
  const blob = await res.blob();
  return new File([blob], file.name, { type: file.mime });
}

/** Chooses files with a hidden `<input type=file>`; resolves empty when the person cancels. */
function pickWithInput(kind: PickKind): Promise<FileSource[]> {
  return new Promise((resolve) => {
    const input = document.createElement('input');
    input.type = 'file';
    input.multiple = kind !== 'camera';
    if (kind === 'photos') input.accept = 'image/*';
    if (kind === 'camera') {
      input.accept = 'image/*';
      input.setAttribute('capture', 'environment');
    }
    input.style.display = 'none';
    const done = (files: File[]) => {
      input.remove();
      resolve(files.map((file) => ({ kind: 'file', file })));
    };
    input.addEventListener('change', () => done(Array.from(input.files ?? [])));
    input.addEventListener('cancel', () => done([]));
    document.body.append(input);
    input.click();
  });
}

/**
 * Sets text and the payload on the next copy: a button click is not a copy event, so a one-shot
 * listener is armed and `execCommand('copy')` fires it. The browser then writes both types.
 */
function copyBoth(text: string, payload: string | null): boolean {
  const onCopy = (e: ClipboardEvent) => {
    e.preventDefault();
    e.clipboardData?.setData('text/plain', text);
    if (payload) e.clipboardData?.setData(ATTACHMENTS_MIME, payload);
  };
  document.addEventListener('copy', onCopy, { once: true });
  let ok = false;
  try {
    ok = document.execCommand('copy');
  } catch {
    ok = false;
  }
  document.removeEventListener('copy', onCopy);
  return ok;
}

export const web: Adapter = {
  pickFiles: pickWithInput,

  async copyAttachment(file) {
    const blob = (await fileOf(file)) as Blob;
    const type = file.mime.startsWith('image/') ? 'image/png' : file.mime;
    await navigator.clipboard.write([
      new ClipboardItem({ [type]: blob.slice(0, blob.size, type) }),
    ]);
  },

  async copyWithAttachments(text, files) {
    const payload = files.length > 0 ? encodePayload(copiedFiles(files)) : null;
    if (copyBoth(text, payload)) return;
    await navigator.clipboard.writeText(text);
  },

  async readClipboardFiles() {
    const out: FileSource[] = [];
    for (const item of await navigator.clipboard.read()) {
      for (const type of item.types) {
        if (type === 'text/plain' || type === 'text/html') continue;
        const blob = await item.getType(type);
        const ext = type.split('/')[1]?.split('+')[0] ?? 'bin';
        out.push({ kind: 'file', file: new File([blob], `pasted.${ext}`, { type }) });
      }
    }
    return { files: out };
  },

  async saveAttachment(file) {
    const blob = await fileOf(file);
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = file.name;
    document.body.append(a);
    a.click();
    a.remove();
    setTimeout(() => URL.revokeObjectURL(url), 10_000);
  },

  async shareAttachment(file) {
    const f = await fileOf(file);
    if (!navigator.canShare?.({ files: [f] })) throw new Error('Sharing is not available here');
    await navigator.share({ files: [f], title: file.name });
  },
};

/** What the screens call: the desktop shell's version in a desktop window, else the web one. */
export const native: Adapter = chooseAdapter();

function chooseAdapter(): Adapter {
  if (!inTauriWindow()) return { ...web };
  if (!isMobileOs) return createDesktopAdapter(web, isMac);
  const bridge = os === 'android' ? androidBridge() : undefined;
  return bridge ? createAndroidAdapter(web, bridge) : { ...web };
}

export const pickFiles = (kind: PickKind = 'any') => native.pickFiles(kind);
export const copyAttachment = (file: Attachment) => native.copyAttachment(file);
export const copyWithAttachments = async (text: string, files: Attachment[]) => {
  await native.copyWithAttachments(text, files);
  // The webview may drop the files' clipboard type on the way back in: the app remembers the copy.
  rememberCopy(text, copiedFiles(files));
};
export const readClipboardFiles = () => native.readClipboardFiles();
export const readPastedPaths = async (): Promise<FileSource[]> =>
  (await native.readPastedPaths?.()) ?? [];
export const saveAttachment = (file: Attachment) => native.saveAttachment(file);
export const shareAttachment = (file: Attachment) => native.shareAttachment(file);
/** Opens a stored file in the system's app by the shell's own way, when it has one. False: use `attachment_open`. */
export const openInSystemApp = async (file: Attachment): Promise<boolean> => {
  if (!native.openAttachment) return false;
  await native.openAttachment(file);
  return true;
};
/** Starts a native drag of a file out of the window; false where the shell cannot (web, Android) or the file is not here. */
export const dragOut = async (file: Attachment): Promise<boolean> => {
  if (!native.dragOut || !file.file_present) return false;
  await native.dragOut(file);
  return true;
};
export const discardPicked = (path: string) => native.discardPicked?.(path);
