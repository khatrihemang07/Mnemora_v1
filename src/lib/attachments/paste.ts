import { ATTACHMENTS_MIME, type CopiedFile, decodePayload } from './payload';

/** The slice of a DataTransfer the paste and drop logic reads (so tests need no DOM). */
export interface TransferLike {
  files?: ArrayLike<File> | null;
  items?: ArrayLike<{ kind: string; getAsFile(): File | null }> | null;
  types?: ArrayLike<string> | readonly string[] | null;
  getData(type: string): string;
}

/**
 * The files a paste or drop carries. `files` is read first; `items` fills in for engines that only
 * list a pasted screenshot there. The same file is never listed twice.
 */
export function transferFiles(dt: TransferLike): File[] {
  const found: File[] = [];
  const seen = (f: File) =>
    found.some((g) => g === f || (g.name === f.name && g.size === f.size && g.type === f.type));
  for (const f of Array.from(dt.files ?? [])) if (!seen(f)) found.push(f);
  if (found.length === 0) {
    for (const item of Array.from(dt.items ?? [])) {
      const f = item.kind === 'file' ? item.getAsFile() : null;
      if (f && !seen(f)) found.push(f);
    }
  }
  return found;
}

/** The text a pasted HTML fragment shows, with its markup, scripts and styles dropped. */
function visibleText(html: string): string {
  return html
    .replace(/<(script|style|head)[\s\S]*?<\/\1>/gi, '')
    .replace(/<[^>]*>/g, '')
    .replace(/&nbsp;/g, ' ')
    .trim();
}

/** What a paste means. `text` passes through to the field untouched; `files` are attached. */
export interface PasteIntent {
  files: File[];
  /** Files of another Mnemora Comment or Entry, to attach again by hash. */
  copied: CopiedFile[];
  /** The paste carries files and nothing the field should insert: stop the default paste. */
  takeOver: boolean;
}

/**
 * A copied picture or a file copied in Finder has files and no HTML text: it is attached, and the
 * field gets nothing (Finder also lists the file's name as text, which would be noise). Text that
 * happens to come with a picture (cells copied from a spreadsheet, a web page's paragraph) is a
 * text paste: the field keeps its own behaviour and nothing is attached. Text from another
 * Mnemora Comment or Entry pastes as text and also brings its files.
 */
export function pasteIntent(dt: TransferLike): PasteIntent {
  const copied = decodePayload(dt.getData(ATTACHMENTS_MIME));
  const files = transferFiles(dt);
  if (files.length === 0) return { files: [], copied, takeOver: false };
  const html = dt.getData('text/html');
  if (html && visibleText(html) !== '') return { files: [], copied, takeOver: false };
  return { files, copied: [], takeOver: true };
}

/** Only `content://`: it is all Kotlin's `ClipboardUris.collect` reads, so a typed `file://` path stays text. */
const CONTENT_URI = /^content:\/\/\S+$/;

/**
 * What a paste on Android means when the webview gave no files. Google Photos (and other apps that
 * copy a `content://` URI) reach the webview as the URI's text or as `<img src="content://…">`
 * HTML, never as a File. Kotlin is asked about the clipboard on every such paste; `takeOver` says
 * the text would only be noise (a bare URI, an image-only fragment, nothing at all), so the field's
 * own paste is stopped at once, before Kotlin answers. Any other text pastes as usual. True: stop it.
 */
export function stopsAndroidPaste(dt: TransferLike): boolean {
  const types = Array.from(dt.types ?? []);
  if (!types.some((t) => t === 'text/plain' || t === 'text/html')) return true;
  const html = types.includes('text/html') ? dt.getData('text/html') : '';
  if (html) return visibleText(html) === '' && /<img\b/i.test(html);
  return CONTENT_URI.test(dt.getData('text/plain').trim());
}

/** Whether a drag carries files (the drop target highlights only for those). */
export function dragHasFiles(dt: Pick<TransferLike, 'types'>): boolean {
  return Array.from(dt.types ?? []).includes('Files');
}
