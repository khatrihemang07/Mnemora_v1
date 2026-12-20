import { detectOs, type Os } from '../platform';

/**
 * The browser-only mock has no `attachment:` scheme; it registers a function that answers with a
 * blob: or data: URL instead. Rust's scheme is the answer everywhere else.
 */
type Resolver = (sha: string, thumb: boolean) => string | undefined;
let resolver: Resolver | null = null;

export function setAttachmentUrlResolver(next: Resolver | null): void {
  resolver = next;
}

/**
 * The one place that builds the URL of an Attachment's file or thumbnail (`<sha>` or
 * `<sha>.thumb`). Android and Windows webviews cannot load a custom scheme as such: Tauri serves it
 * on `http://<scheme>.localhost` there.
 */
export function attachmentUrl(sha: string, thumb = false, os: Os = detectOs()): string {
  const mocked = resolver?.(sha, thumb);
  if (mocked !== undefined) return mocked;
  const path = thumb ? `${sha}.thumb` : sha;
  return os === 'android' || os === 'windows'
    ? `http://attachment.localhost/${path}`
    : `attachment://localhost/${path}`;
}
