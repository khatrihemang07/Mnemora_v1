/** What a person can type into: a right-click there keeps Cut, Copy, Paste and spelling. */
export const EDITABLE_SELECTOR =
  'input, textarea, [contenteditable]:not([contenteditable="false"]), .cm-editor';

/** Whether a right-click on `target` keeps the webview's own menu (Cut, Copy, Paste, spelling). */
export function keepsNativeMenu(target: EventTarget | null, selectedText: string): boolean {
  if (selectedText.trim() !== '') return true;
  const el = target as Element | null;
  if (!el || typeof el.closest !== 'function') return false;
  return el.closest(EDITABLE_SELECTOR) !== null;
}

/**
 * Hides the webview's default menu (Reload, Back, Inspect) everywhere except over text the person can
 * edit or has selected. Rows that open their own menu call `preventDefault()` themselves, so this
 * listener, in the bubble phase on the document, only adds to them. Returns the remover.
 */
export function installContextMenuGuard(doc: Document = document): () => void {
  const onContextMenu = (e: MouseEvent) => {
    if (e.defaultPrevented) return;
    if (!keepsNativeMenu(e.target, doc.defaultView?.getSelection()?.toString() ?? ''))
      e.preventDefault();
  };
  doc.addEventListener('contextmenu', onContextMenu);
  return () => doc.removeEventListener('contextmenu', onContextMenu);
}
