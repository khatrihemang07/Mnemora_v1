import { type FileSource, readClipboardFiles } from './adapter';
import { dragHasFiles, pasteIntent } from './paste';
import type { PendingFiles } from './pending.svelte';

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
    if (intent.copied.length > 0) pending().addCopied(intent.copied);
    if (intent.files.length === 0) return;
    pending().add(intent.files.map((file): FileSource => ({ kind: 'file', file })));
    if (intent.takeOver) {
      e.preventDefault();
      e.stopPropagation();
    }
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
  el.addEventListener('paste', onPaste, true);
  el.addEventListener('dragenter', onEnter);
  el.addEventListener('dragover', onOver, true);
  el.addEventListener('dragleave', onLeave);
  el.addEventListener('drop', onDrop, true);
  return {
    destroy() {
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
