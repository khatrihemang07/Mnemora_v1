import type { CopiedFile } from './payload';

/**
 * The last Comment or Entry copied inside Mnemora: its text and its files. A paste carries the
 * files in a custom clipboard type where the webview keeps it (a browser), but WKWebView keeps
 * custom types only as private pasteboard data and a paste never sees them. So the app remembers
 * the copy itself, and a paste whose text is the copied text brings the files along.
 */
let last: { text: string; files: CopiedFile[] } | null = null;

/** Whitespace-insensitive, so a paste that re-wraps or trims lines still matches. */
export const normalise = (text: string): string => text.replace(/\s+/g, ' ').trim();

/** Remembers a copy (a copy of no files forgets the previous one: it is the clipboard's owner now). */
export function rememberCopy(text: string, files: CopiedFile[]): void {
  const key = normalise(text);
  last = files.length > 0 && key !== '' ? { text: key, files } : null;
}

export function forgetCopy(): void {
  last = null;
}

/** The files of the last copy when `pasted` is its text, else none. */
export function filesForPastedText(pasted: string | null | undefined): CopiedFile[] {
  if (!last || !pasted) return [];
  return normalise(pasted) === last.text ? last.files : [];
}

/**
 * What a paste added to a field, from its text before and after: the part between the common
 * start and the common end. Empty when nothing was added.
 */
export function insertedText(before: string, after: string): string {
  if (after.length <= before.length) return '';
  let start = 0;
  while (start < before.length && before[start] === after[start]) start++;
  let end = 0;
  while (
    end < before.length - start &&
    before[before.length - 1 - end] === after[after.length - 1 - end]
  )
    end++;
  return after.slice(start, after.length - end);
}
