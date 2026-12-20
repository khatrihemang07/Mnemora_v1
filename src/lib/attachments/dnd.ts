import { type FileSource, readClipboardFiles, readPastedPaths } from './adapter';
import { androidBridge } from './android';
import { filesForPastedText, insertedText } from './last-copy';
import { dragHasFiles, pasteIntent } from './paste';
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

/** Whether a paste carries nothing the field can insert: no text of any kind. */
const holdsNoText = (dt: Pick<DataTransfer, 'types'>): boolean =>
  !Array.from(dt.types ?? []).some((t) => t === 'text/plain' || t === 'text/html');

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
      if (copied.length === 0 && holdsNoText(e.clipboardData) && androidBridge())
        void pasteClipboardFiles(pending());
      return;
    }
    const fromWeb = intent.files.map((file): FileSource => ({ kind: 'file', file }));
    if (!intent.takeOver) {
      pending().add(fromWeb);
      return;
    }
    e.preventDefault();
    e.stopPropagation();
    // A file copied in Finder reaches the webview as its icon: the desktop shell reads the real
    // paths from the pasteboard, and the icon is used only when it has none.
    const target = pending();
    void readPastedPaths()
      .catch((): FileSource[] => [])
      .then((paths) => target.add(paths.length > 0 ? paths : fromWeb));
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
    pending().add(files.map((file): FileSource => ({ kind: 'file', file })));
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

/** The long-press Paste on a phone, and ⌘⇧V's files: whatever the clipboard holds as files joins the chips. */
export async function pasteClipboardFiles(pending: PendingFiles): Promise<void> {
  try {
    pending.add(await readClipboardFiles());
  } catch {
    // The clipboard holds no files, or reading it was refused: nothing to attach.
  }
}

/**
 * ⌘⇧V (Paste and Match Style): files the clipboard holds go to the composer the cursor is in; with
 * none, the field gets the plain text (the shell's Paste and Match Style).
 */
export async function pastePlain(
  plainText: () => Promise<unknown>,
  composer: Composer | null = focusedComposer(),
): Promise<void> {
  if (composer) {
    try {
      const files = await readClipboardFiles();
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
  await plainText();
  // The native paste gives the screen no text: what it added to the field says if it was a copy.
  await new Promise((resolve) => setTimeout(resolve, 60));
  const files = filesForPastedText(insertedText(before, textOf()));
  if (files.length > 0) composer.pending().addCopied(files);
}

/** What a drag from Finder reports to the screen: `over` for hover, `drop` with paths. */
export type NativeDrag =
  | { type: 'enter' | 'over'; position: { x: number; y: number } }
  | { type: 'drop'; paths: string[]; position: { x: number; y: number } }
  | { type: 'leave' };

/**
 * Sends a drag from Finder to the composer under the pointer: it is outlined while the drag is
 * over it and receives the files on drop. `scale` turns the shell's physical pixels into CSS ones.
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
