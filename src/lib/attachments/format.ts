/** "1.4 MB", "820 KB", "12 B": sizes read in the decimal units a file manager shows. */
export function formatSize(bytes: number): string {
  if (bytes < 1000) return `${bytes} B`;
  const units = ['KB', 'MB', 'GB'];
  let value = bytes / 1000;
  let unit = 0;
  while (value >= 1000 && unit < units.length - 1) {
    value /= 1000;
    unit += 1;
  }
  const text = value >= 100 || Number.isInteger(value) ? value.toFixed(0) : value.toFixed(1);
  return `${text} ${units[unit]}`;
}

export const isImage = (mime: string): boolean => mime.startsWith('image/');

/** The tallest a picture stands among a Comment's words, in px. */
export const INLINE_IMAGE_MAX_HEIGHT = 290;

/**
 * The box a picture is drawn in inline, from its own size: its shape kept, never enlarged, at most
 * `INLINE_IMAGE_MAX_HEIGHT` tall. Null when the size is not known.
 */
export function inlineImageBox(
  width: number | null,
  height: number | null,
): { width: number; height: number } | null {
  if (!width || !height) return null;
  const tall = Math.min(height, INLINE_IMAGE_MAX_HEIGHT);
  return { width: Math.round((width * tall) / height), height: tall };
}

/** The words for a kind of file, for the chip's icon choice and its accessible name. */
export type FileKind = 'image' | 'pdf' | 'audio' | 'video' | 'archive' | 'text' | 'file';

export function fileKind(mime: string, name = ''): FileKind {
  if (isImage(mime)) return 'image';
  if (mime === 'application/pdf' || /\.pdf$/i.test(name)) return 'pdf';
  if (mime.startsWith('audio/')) return 'audio';
  if (mime.startsWith('video/')) return 'video';
  if (/zip|compressed|tar|gzip|7z|rar/.test(mime) || /\.(zip|tar|gz|7z|rar)$/i.test(name))
    return 'archive';
  if (mime.startsWith('text/') || /\.(txt|md|csv|json)$/i.test(name)) return 'text';
  return 'file';
}
