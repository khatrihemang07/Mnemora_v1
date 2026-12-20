/**
 * The browser mock of Attachments (ADR 0030): the `attachment_*` commands and the `*_with_files`
 * variants, in memory. Files are blob: or data: URLs; the same bytes are one file, as in Rust.
 * Dev only. Seeds (`seedAttachments`): a Comment with two pictures and a PDF, a Journal Entry with
 * a picture and a picture whose file has not arrived (`file_present: false`), and Task notes with a
 * picture and a PDF. Console: `__attachmentsMock.arrive(sha)` makes a missing file arrive.
 */
import { MAX_FILE_BYTES } from '../attachments/format';
import { setAttachmentUrlResolver } from '../attachments/url';
import type { AppError, Attachment, StagedFile } from './bindings';
import { setImportBytesHook } from './import-bytes';
import { keyAfter } from './mock-todo-order';

const fail = (
  code: AppError['code'],
  message: string,
  details: string | null = null,
): AppError => ({
  code,
  message,
  details,
});

interface StoredFile {
  name: string;
  mime: string;
  size: number;
  width: number | null;
  height: number | null;
  url: string;
  thumbUrl: string | null;
  present: boolean;
}

type Row = Attachment & { removed: boolean };

/** What the mock asks of the Todo and Journal mocks. */
export interface OwnersOfFiles {
  todo: {
    handle: (cmd: string, a: Record<string, unknown>) => unknown;
    commentBody: (id: string) => string | undefined;
  };
  journal: {
    handle: (cmd: string, a: Record<string, unknown>) => unknown;
    bodyOf: (id: string) => string | undefined;
  };
}

const WITH_FILES = new Set([
  'todo_comment_add_with_files',
  'todo_comment_edit_with_files',
  'todo_task_change_notes_files',
  'journal_entry_create_with_files',
  'journal_entry_update_with_files',
]);

/** A 64-digit lowercase hex name for seeds, which have no bytes to hash. */
export function fakeSha(seed: string): string {
  let h = 2166136261;
  let out = '';
  for (let round = 0; out.length < 64; round++) {
    for (const ch of `${seed}:${round}`) h = Math.imul(h ^ ch.charCodeAt(0), 16777619) >>> 0;
    out += h.toString(16).padStart(8, '0');
  }
  return out.slice(0, 64);
}

const hex = (buf: ArrayBuffer) =>
  [...new Uint8Array(buf)].map((b) => b.toString(16).padStart(2, '0')).join('');

const MIME_BY_EXT: Record<string, string> = {
  png: 'image/png',
  jpg: 'image/jpeg',
  jpeg: 'image/jpeg',
  gif: 'image/gif',
  webp: 'image/webp',
  pdf: 'application/pdf',
  txt: 'text/plain',
  md: 'text/markdown',
  csv: 'text/csv',
  zip: 'application/zip',
};

/** A picture for a seed: a soft gradient with a caption, as an SVG data URL. */
export function seedPicture(label: string, hue: number): string {
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="640" height="480"><defs><linearGradient id="g" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="lch(72% 45 ${hue})"/><stop offset="1" stop-color="lch(48% 50 ${(hue + 50) % 360})"/></linearGradient></defs><rect width="640" height="480" fill="url(#g)"/><text x="320" y="260" font-family="sans-serif" font-size="44" text-anchor="middle" fill="white">${label}</text></svg>`;
  return `data:image/svg+xml;utf8,${encodeURIComponent(svg)}`;
}

export function createAttachmentsMock(owners: OwnersOfFiles) {
  const files = new Map<string, StoredFile>();
  const rows: Row[] = [];
  let tick = 0;

  setAttachmentUrlResolver((sha, thumb) => {
    const f = files.get(sha);
    if (!f) return undefined;
    return thumb ? (f.thumbUrl ?? undefined) : f.url;
  });

  const wire = (r: Row): Attachment => {
    const { removed: _removed, ...row } = r;
    const f = files.get(row.sha256);
    return { ...row, file_present: f?.present ?? false, thumb_present: f?.thumbUrl != null };
  };

  const stagedOf = (sha: string): StagedFile => {
    const f = files.get(sha);
    if (!f) throw fail('not_found', 'That file is not in the store');
    return {
      sha256: sha,
      name: f.name,
      mime: f.mime,
      size: f.size,
      width: f.width,
      height: f.height,
      thumb: f.thumbUrl !== null,
    };
  };

  async function importFile(
    name: string,
    mimeHint: string | null,
    bytes: Uint8Array,
  ): Promise<StagedFile> {
    if (bytes.byteLength > MAX_FILE_BYTES) {
      throw fail('validation', 'That file is over 25 MB', 'too_large');
    }
    const sha = hex(await crypto.subtle.digest('SHA-256', bytes as BufferSource));
    if (!files.has(sha)) {
      const ext = name.split('.').pop()?.toLowerCase() ?? '';
      const mime = mimeHint || MIME_BY_EXT[ext] || 'application/octet-stream';
      const blob = new Blob([bytes as BlobPart], { type: mime });
      const url = URL.createObjectURL(blob);
      let width: number | null = null;
      let height: number | null = null;
      if (mime.startsWith('image/')) {
        try {
          const bmp = await createImageBitmap(blob);
          width = bmp.width;
          height = bmp.height;
          bmp.close();
        } catch {
          // A picture the browser cannot read still attaches, without its size.
        }
      }
      files.set(sha, {
        name,
        mime,
        size: bytes.byteLength,
        width,
        height,
        url,
        thumbUrl: mime.startsWith('image/') ? url : null,
        present: true,
      });
    }
    return { ...stagedOf(sha), name };
  }

  setImportBytesHook(async (name, mime, bytes) => {
    try {
      return { status: 'ok', data: await importFile(name, mime, bytes) };
    } catch (e) {
      return { status: 'error', error: e as AppError };
    }
  });

  const liveOf = (kind: string, id: string) =>
    rows
      .filter((r) => r.owner_kind === kind && r.owner_id === id && !r.removed)
      .sort((a, b) => (a.sort_key < b.sort_key ? -1 : 1));

  function attach(kind: string, id: string, staged: StagedFile[]): void {
    for (const s of staged) {
      if (!files.has(s.sha256)) throw fail('not_found', 'That file is not in the store');
      const last = liveOf(kind, id).at(-1)?.sort_key ?? null;
      const now = Date.now() + ++tick;
      rows.push({
        id: crypto.randomUUID(),
        owner_kind: kind,
        owner_id: id,
        sha256: s.sha256,
        name: s.name,
        mime: s.mime,
        size: s.size,
        width: s.width,
        height: s.height,
        sort_key: keyAfter(last),
        created_at: now,
        updated_at: now,
        file_present: true,
        thumb_present: true,
        removed: false,
      });
    }
  }

  const bodyOf = (kind: string, id: string): string | undefined =>
    kind === 'comment'
      ? owners.todo.commentBody(id)
      : kind === 'entry'
        ? owners.journal.bodyOf(id)
        : undefined;

  /** Removing by id: a Comment or Entry with no text keeps at least one file. */
  function detach(ids: string[], kind: string, owner: string): void {
    for (const id of ids) {
      const row = rows.find((r) => r.id === id && !r.removed);
      if (!row || row.owner_kind !== kind || row.owner_id !== owner) continue;
      row.removed = true;
      row.updated_at = Date.now() + ++tick;
    }
  }

  /** A Comment or Entry must keep text or a file after an edit; notes may be empty. */
  const checkLeft = (
    kind: string,
    id: string,
    text: string,
    add: unknown[],
    remove: string[],
    what: string,
  ) => {
    if (kind === 'task_notes' || text.trim() !== '') return;
    const left = liveOf(kind, id).filter((r) => !remove.includes(r.id)).length + add.length;
    if (left === 0) throw fail('validation', `${what} needs text or a file.`);
  };

  const staged = (v: unknown) => (v as StagedFile[] | undefined) ?? [];
  const ids = (v: unknown) => (v as string[] | undefined) ?? [];

  return {
    handles: (cmd: string) => cmd.startsWith('attachment_') || WITH_FILES.has(cmd),

    /** Puts a file into the store without bytes: a seed, or a file that has not arrived yet. */
    seedFile(
      seed: string,
      name: string,
      mime: string,
      size: number,
      url: string,
      present = true,
    ): StagedFile {
      const sha = fakeSha(seed);
      const image = mime.startsWith('image/');
      files.set(sha, {
        name,
        mime,
        size,
        width: image ? 640 : null,
        height: image ? 480 : null,
        url,
        thumbUrl: image ? url : null,
        present,
      });
      return stagedOf(sha);
    },
    attach,
    arrive: (sha: string) => {
      const f = files.get(sha);
      if (f) f.present = true;
    },

    handle(cmd: string, a: Record<string, unknown>): unknown {
      switch (cmd) {
        case 'attachment_import_path':
          throw fail('io', "The browser can't read a file by its path");
        case 'attachment_list': {
          const kind = String(a.ownerKind);
          return (a.ownerIds as string[]).flatMap((id) => liveOf(kind, id).map(wire));
        }
        case 'attachment_remove': {
          const row = rows.find((r) => r.id === a.id && !r.removed);
          if (!row) throw fail('not_found', 'That file no longer exists');
          if (
            liveOf(row.owner_kind, row.owner_id).length === 1 &&
            (bodyOf(row.owner_kind, row.owner_id) ?? 'x').trim() === ''
          ) {
            const what = row.owner_kind === 'entry' ? 'An Entry' : 'A comment';
            throw fail('validation', `${what} needs text or a file. Delete it instead.`);
          }
          row.removed = true;
          row.updated_at = Date.now() + ++tick;
          return wire(row);
        }
        case 'attachment_restore': {
          const row = rows.find((r) => r.id === a.id);
          if (!row) throw fail('not_found', 'That file no longer exists');
          row.removed = false;
          row.updated_at = Date.now() + ++tick;
          return wire(row);
        }
        case 'attachment_reorder': {
          const row = rows.find((r) => r.id === a.id && !r.removed);
          if (!row) throw fail('not_found', 'That file no longer exists');
          const mates = liveOf(row.owner_kind, row.owner_id).filter((r) => r !== row);
          const at = a.after === null ? -1 : mates.findIndex((r) => r.id === a.after);
          row.sort_key = keyAfter(at < 0 ? null : (mates[at]?.sort_key ?? null));
          return wire(row);
        }
        case 'attachment_open': {
          const f = files.get(String(a.sha));
          if (!f?.present) throw fail('not_found', 'That file has not arrived yet');
          window.open(f.url, '_blank', 'noopener');
          return null;
        }
        case 'attachment_reveal':
          console.info('[mock] reveal', a.sha);
          return null;
        case 'attachment_path':
          return files.get(String(a.sha))?.present ? `/mock/attachments/${String(a.sha)}` : null;

        case 'todo_comment_add_with_files': {
          const body = String(a.body ?? '');
          if (body.trim() === '' && staged(a.files).length === 0) {
            throw fail('validation', 'A comment needs text or a file');
          }
          const c = owners.todo.handle('todo_comment_add', {
            taskId: a.taskId,
            body,
            allowBlank: true,
          }) as { id: string };
          attach('comment', c.id, staged(a.files));
          return c;
        }
        case 'todo_comment_edit_with_files': {
          const id = String(a.id);
          const body = String(a.body ?? '');
          checkLeft('comment', id, body, staged(a.add), ids(a.remove), 'A comment');
          const edited = owners.todo.handle('todo_comment_edit', { id, body, allowBlank: true });
          detach(ids(a.remove), 'comment', id);
          attach('comment', id, staged(a.add));
          return edited;
        }
        case 'todo_task_change_notes_files': {
          const id = String(a.taskId);
          detach(ids(a.remove), 'task_notes', id);
          attach('task_notes', id, staged(a.add));
          return null;
        }
        case 'journal_entry_create_with_files': {
          const entry = a.entry as { text: string };
          if (entry.text.trim() === '' && staged(a.files).length === 0) {
            throw fail('validation', "An Entry can't be blank");
          }
          const e = owners.journal.handle('journal_entry_create', {
            entry: a.entry,
            allowBlank: true,
          }) as { id: string };
          attach('entry', e.id, staged(a.files));
          return e;
        }
        case 'journal_entry_update_with_files': {
          const id = String(a.id);
          const text = String(a.text ?? '');
          checkLeft('entry', id, text, staged(a.add), ids(a.remove), 'An Entry');
          const updated = owners.journal.handle('journal_entry_update', { ...a, allowBlank: true });
          detach(ids(a.remove), 'entry', id);
          attach('entry', id, staged(a.add));
          return updated;
        }
        default:
          return undefined;
      }
    },
  };
}
