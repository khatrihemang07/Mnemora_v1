import type { Attachment, StagedFile } from '../ipc/bindings';

/** The clipboard type that carries a copied Comment's or Entry's files next to its text. */
export const ATTACHMENTS_MIME = 'application/x-mnemora-attachments';

/** What a copy remembers of one file: enough to attach the same stored file again. */
export interface CopiedFile {
  sha256: string;
  name: string;
  mime: string;
  size: number;
  width: number | null;
  height: number | null;
  thumb: boolean;
}

export function copiedFiles(files: Attachment[]): CopiedFile[] {
  return files.map((f) => ({
    sha256: f.sha256,
    name: f.name,
    mime: f.mime,
    size: f.size,
    width: f.width,
    height: f.height,
    thumb: f.thumb_present,
  }));
}

export const encodePayload = (files: CopiedFile[]): string => JSON.stringify({ v: 1, files });

const isText = (v: unknown): v is string => typeof v === 'string' && v !== '';
const isNum = (v: unknown): v is number => typeof v === 'number' && Number.isFinite(v);
const orNull = (v: unknown): number | null => (isNum(v) ? v : null);

/** Reads a payload back; anything that is not one gives no files, never an error. */
export function decodePayload(raw: string | null | undefined): CopiedFile[] {
  if (!raw) return [];
  try {
    const parsed: unknown = JSON.parse(raw);
    const files = (parsed as { files?: unknown })?.files;
    if (!Array.isArray(files)) return [];
    const out: CopiedFile[] = [];
    for (const f of files) {
      if (!f || typeof f !== 'object') continue;
      const o = f as Record<string, unknown>;
      if (!isText(o.sha256) || !/^[0-9a-f]{64}$/.test(o.sha256) || !isText(o.name)) continue;
      out.push({
        sha256: o.sha256,
        name: o.name,
        mime: isText(o.mime) ? o.mime : 'application/octet-stream',
        size: isNum(o.size) ? o.size : 0,
        width: orNull(o.width),
        height: orNull(o.height),
        thumb: o.thumb === true,
      });
    }
    return out;
  } catch {
    return [];
  }
}

/** A copied file as the create and edit commands take it back: no upload, the same stored file. */
export const stagedOf = (f: CopiedFile): StagedFile => ({
  sha256: f.sha256,
  name: f.name,
  mime: f.mime,
  size: f.size,
  width: f.width,
  height: f.height,
  thumb: f.thumb,
});
