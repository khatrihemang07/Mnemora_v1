import { notify } from '../ui/toast';
import {
  type ClipboardFiles,
  type FileSource,
  readClipboardFiles,
  readPastedPaths,
} from './adapter';
import { androidBridge } from './android';
import { filesForPastedText, insertedText } from './last-copy';
import { dragHasFiles, pasteIntent, stopsAndroidPaste } from './paste';
import type { PendingFiles } from './pending.svelte';

/** A composer that takes files, as the desktop's drop and ⌘⇧V find it. */
export interface Composer {
  el: HTMLElement;
  pending: () => PendingFiles;
  mark(on: boolean): void;
}

const composers = new Set<Composer>();

/**
 * The innermost composer holding `target` (a Comment's editor inside a card that also takes files
 * is the one meant), or null.
 */
export function composerHolding(
  target: Element | null,
  all: Iterable<Composer> = composers,
): Composer | null {
  if (!target) return null;
  const holding = [...all].filter((c) => c.el.contains(target));
  return holding.find((c) => !holding.some((o) => o !== c && c.el.contains(o.el))) ?? null;
}

/** The composer under a point (CSS pixels), for a file dropped from Finder. */
export function composerAt(x: number, y: number): Composer | null {
  return composerHolding(document.elementFromPoint(x, y));
}

/** The composer the cursor is in: ⌘⇧V attaches to it. */
export const focusedComposer = (): Composer | null => composerHolding(document.activeElement);

/**
 * Makes a composer take pasted and dropped files: a Svelte action for its wrapping element.
 * The paste listener runs in the capture phase, ahead of the field's own handler (the Markdown
 * editor turns pasted HTML into Markdown), and stops a paste only when it was files alone. Every
 * other paste, text included, reaches the field unchanged. `data-dropping` marks the element while a file is dragged over it.
 */
export function takesFiles(el: HTMLElement, pending: () => PendingFiles) {
  const onPaste = (e: ClipboardEvent) => {
    if (!e.clipboardData) return;
    const intent = pasteIntent(e.clipboardData);
    // The files of a Comment or Entry copied here: from the clipboard type where the webview keeps
    // it, else from the app's own memory of the copy, matched on the pasted text.
    const copied =
      intent.copied.length > 0
        ? intent.copied
        : filesForPastedText(e.clipboardData.getData('text/plain'));
    if (copied.length > 0) pending().addCopied(copied);
    if (intent.files.length === 0) {
      if (copied.length === 0 && androidBridge()) {
        // Photos and other apps copy a content:// URI the webview shows as text, never as a File:
        // Kotlin reads the clipboard itself, on every paste.
        console.debug('paste: no web files, asking the phone', Array.from(e.clipboardData.types));
        const text = e.clipboardData.getData('text/plain');
        const stopped = stopsAndroidPaste(e.clipboardData);
        if (stopped) {
          e.preventDefault();
          e.stopPropagation();
        }
        // The page took the paste from the field: if the phone finds no file, the text goes back.
        void pasteClipboardFiles(pending(), stopped && text ? () => insertText(text) : undefined);
      }
      return;
    }
    const fromWeb = intent.files.map((file): FileSource => ({ kind: 'file', file }));
    if (!intent.takeOver) {
      if (androidBridge()) void pasteFilesOnAndroid(pending(), fromWeb);
      else addNonEmpty(pending(), fromWeb);
      return;
    }
    e.preventDefault();
    e.stopPropagation();
    if (androidBridge()) {
      void pasteFilesOnAndroid(pending(), fromWeb);
      return;
    }
    // A file copied in Finder reaches the webview as its icon: the desktop shell reads the real
    // paths from the pasteboard, and the icon is used only when it has none.
    const target = pending();
    void readPastedPaths()
      .catch((): FileSource[] => [])
      .then((paths) => addNonEmpty(target, paths.length > 0 ? paths : fromWeb));
  };
  let depth = 0;
  const mark = (on: boolean) => el.toggleAttribute('data-dropping', on);
  const onEnter = (e: DragEvent) => {
    if (!e.dataTransfer || !dragHasFiles(e.dataTransfer)) return;
    depth += 1;
    mark(true);
  };
  const onOver = (e: DragEvent) => {
    if (!e.dataTransfer || !dragHasFiles(e.dataTransfer)) return;
    e.preventDefault();
    e.dataTransfer.dropEffect = 'copy';
    // Some engines send no dragenter for the element itself: being over it is enough.
    if (depth === 0) depth = 1;
    mark(true);
  };
  const onLeave = () => {
    depth = Math.max(0, depth - 1);
    if (depth === 0) mark(false);
  };
  const onDrop = (e: DragEvent) => {
    depth = 0;
    mark(false);
    if (!e.dataTransfer || !dragHasFiles(e.dataTransfer)) return;
    e.preventDefault();
    e.stopPropagation();
    const files = Array.from(e.dataTransfer.files);
    addNonEmpty(
      pending(),
      files.map((file): FileSource => ({ kind: 'file', file })),
    );
  };
  const composer: Composer = { el, pending, mark };
  composers.add(composer);
  el.addEventListener('paste', onPaste, true);
  el.addEventListener('dragenter', onEnter);
  el.addEventListener('dragover', onOver, true);
  el.addEventListener('dragleave', onLeave);
  el.addEventListener('drop', onDrop, true);
  return {
    destroy() {
      composers.delete(composer);
      el.removeEventListener('paste', onPaste, true);
      el.removeEventListener('dragenter', onEnter);
      el.removeEventListener('dragover', onOver, true);
      el.removeEventListener('dragleave', onLeave);
      el.removeEventListener('drop', onDrop, true);
    },
  };
}

/** Sources that hold bytes. A `File` of 0 bytes is a clipboard item the webview could not read. */
export const nonEmpty = (sources: FileSource[]): FileSource[] =>
  sources.filter((s) => s.kind !== 'file' || s.file.size > 0);

/** Said when the clipboard pointed at files and none could be read. */
export const UNREADABLE_COPY = "Couldn't read the copied file";

/** Adds what holds bytes; a paste of only empty files is ignored with a toast, never imported. */
export function addNonEmpty(pending: PendingFiles, sources: FileSource[]): void {
  const usable = nonEmpty(sources);
  if (usable.length < sources.length) notify("Couldn't read that file");
  if (usable.length > 0) pending.add(usable);
}

/**
 * A pasted file on Android. The webview cannot read a `content://` URI, so its `File` is often
 * empty: the clipboard is read natively first (the bridge copies the URI to the cache), and the
 * webview's own files are used only when that finds nothing (a bare bitmap).
 */
export async function pasteFilesOnAndroid(
  pending: PendingFiles,
  fromWeb: FileSource[],
  read: () => Promise<ClipboardFiles> = readClipboardFiles,
): Promise<void> {
  let native: ClipboardFiles = { files: [] };
  try {
    native = await read();
  } catch {
    // Fall back to what the webview gave.
  }
  if (native.files.length > 0) pending.add(native.files);
  // The webview's own empty Files would add a second, vaguer toast: this one says what happened.
  else if (native.reason === 'unreadable' && nonEmpty(fromWeb).length === 0)
    notify(UNREADABLE_COPY);
  else addNonEmpty(pending, fromWeb);
}

/** The long-press Paste on a phone, and ⌘⇧V's files: whatever the clipboard holds as files joins the chips. */
export async function pasteClipboardFiles(
  pending: PendingFiles,
  restore?: () => void,
  read: () => Promise<ClipboardFiles> = readClipboardFiles,
): Promise<void> {
  let found: ClipboardFiles = { files: [] };
  try {
    found = await read();
  } catch {
    // The clipboard holds no files, or reading it was refused: nothing to attach.
  }
  if (found.files.length > 0) {
    pending.add(found.files);
    return;
  }
  if (found.reason === 'unreadable') notify(UNREADABLE_COPY);
  restore?.();
}

/** Types `text` into the focused field, as a paste would have. */
function insertText(text: string): void {
  document.execCommand('insertText', false, text);
}

/**
 * Watches the field for a paste that lands. The shell's native paste reaches a web field with a
 * `paste` event that is cancelled and carries no data, whatever the clipboard holds, so that event
 * says nothing; what does is the field changing (a DOM mutation, or an `input` event in a plain
 * input), or a `paste` event that carries plain text. Nothing seen: the paste gave the field nothing.
 */
function watchPaste(field: Element | null): { reached: () => boolean; stop: () => void } {
  let seen = false;
  const onPaste = (event: Event) => {
    if ((event as ClipboardEvent).clipboardData?.getData('text/plain')) seen = true;
  };
  const onInput = () => {
    seen = true;
  };
  const events = ['beforeinput', 'input'];
  document.addEventListener('paste', onPaste, true);
  for (const name of events) document.addEventListener(name, onInput, true);
  const observer = field ? new MutationObserver(onInput) : null;
  observer?.observe(field as Node, { subtree: true, childList: true, characterData: true });
  return {
    reached: () => seen || (observer?.takeRecords().length ?? 0) > 0,
    stop: () => {
      document.removeEventListener('paste', onPaste, true);
      for (const name of events) document.removeEventListener(name, onInput, true);
      observer?.disconnect();
    },
  };
}

/**
 * ⌘⇧V (Paste and Match Style): files the clipboard holds go to the composer the cursor is in; with
 * none, the field gets the plain text (the shell's Paste and Match Style), or `clipboardText` typed
 * in when that paste added nothing.
 */
export async function pastePlain(
  plainText: () => Promise<unknown>,
  composer: Composer | null = focusedComposer(),
  clipboardText: () => Promise<string> = async () => '',
): Promise<void> {
  if (composer) {
    try {
      const { files } = await readClipboardFiles();
      if (files.length > 0) {
        composer.pending().add(files);
        return;
      }
    } catch {
      // Nothing readable as files: it is a text paste.
    }
  }
  if (!composer) {
    await plainText();
    return;
  }
  const field = document.activeElement as (HTMLElement & { value?: string }) | null;
  const textOf = () => field?.value ?? field?.textContent ?? '';
  const before = textOf();
  // Whether a paste reached the field decides the fallback, not the field's text: a selection
  // identical to the clipboard leaves the text unchanged after a paste that worked.
  const watch = watchPaste(field);
  try {
    await plainText();
    await new Promise((resolve) => setTimeout(resolve, 60));
  } finally {
    watch.stop();
  }
  const reached = watch.reached();
  if (!reached) {
    // The webview's paste carried no plain text (a clipboard of only RTF): type the text in.
    const text = await clipboardText().catch(() => '');
    if (text) insertText(text);
    return;
  }
  if (textOf() === before) return;
  const files = filesForPastedText(insertedText(before, textOf()));
  if (files.length > 0) composer.pending().addCopied(files);
}

/** What a drag from Finder reports to the screen: `over` for hover, `drop` with paths. */
export type NativeDrag =
  | { type: 'enter' | 'over'; position: { x: number; y: number } }
  | { type: 'drop'; paths: string[]; position: { x: number; y: number } }
  | { type: 'leave' };

/**
 * The divisor that turns a drag position from the shell into CSS pixels. Tauri types it as
 * physical, but on macOS wry reports AppKit points (`draggingLocation`), which already are CSS
 * pixels; Windows reports physical pixels.
 */
export const dragScale = (mac: boolean, devicePixelRatio: number): number =>
  mac ? 1 : devicePixelRatio || 1;

/**
 * Sends a drag from Finder to the composer under the pointer: it is outlined while the drag is
 * over it and receives the files on drop. `scale` turns the shell's pixels into CSS ones (see `dragScale`).
 * Nothing under the pointer: the drop is ignored.
 */
export function routeNativeDrag(
  drag: NativeDrag,
  scale: number,
  toSource: (path: string) => FileSource,
  state: { over: Composer | null },
  at: (x: number, y: number) => Composer | null = composerAt,
): void {
  const hover = (next: Composer | null) => {
    if (state.over === next) return;
    state.over?.mark(false);
    next?.mark(true);
    state.over = next;
  };
  if (drag.type === 'leave') {
    hover(null);
    return;
  }
  const target = at(drag.position.x / scale, drag.position.y / scale);
  if (drag.type !== 'drop') {
    hover(target);
    return;
  }
  hover(null);
  target?.pending().add(drag.paths.map(toSource));
}
