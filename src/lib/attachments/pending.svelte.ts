import { untrack } from 'svelte';
import { type AppError, ATTACHMENT_MAX_BYTES, commands, type StagedFile } from '../ipc/bindings';
import { attachmentImportBytes } from '../ipc/import-bytes';
import { IpcError, unwrap } from '../ipc/unwrap';
import { notify } from '../ui/toast';
import { discardPicked, type FileSource, type PickKind, pickFiles } from './adapter';
import { isImage } from './format';
import { type CopiedFile, stagedOf } from './payload';
import { attachmentUrl } from './url';

/** One file on its way to a Comment, an Entry or Task notes. */
export interface PendingItem {
  key: string;
  name: string;
  size: number | null;
  /** The type the picker or clipboard gave (the stored file's own type is `staged.mime`). */
  mime: string | null;
  state: 'importing' | 'ready' | 'error';
  staged: StagedFile | null;
  error: string | null;
  /** A picture to show while importing: an object URL of the file itself. */
  preview: string | null;
}

/** What importing needs, so tests run without Rust. */
export interface PendingDeps {
  importFile(file: File): Promise<StagedFile>;
  importPath(path: string): Promise<StagedFile>;
  pick(kind: PickKind): Promise<FileSource[]>;
  makePreview(file: File): string | null;
  freePreview(url: string): void;
}

export const OVER_LIMIT = 'Over 25 MB: not sent';

const realDeps: PendingDeps = {
  importFile: async (file) =>
    unwrap(
      attachmentImportBytes(file.name, file.type || null, new Uint8Array(await file.arrayBuffer())),
    ),
  importPath: async (path) => {
    try {
      return await unwrap(commands.attachmentImportPath(path));
    } finally {
      // Android hands a file over as a copy in the cache: it is in the store now (or failed).
      discardPicked(path);
    }
  },
  pick: pickFiles,
  makePreview: (file) => (isImage(file.type) ? URL.createObjectURL(file) : null),
  freePreview: (url) => URL.revokeObjectURL(url),
};

/** The words under a failed chip. */
export function importErrorText(e: unknown): string {
  if (e instanceof IpcError) return e.details === 'too_large' ? OVER_LIMIT : e.message;
  if (e && typeof e === 'object' && !(e instanceof Error) && 'message' in e)
    return String((e as AppError).message);
  return "Couldn't add this file";
}

let counter = 0;
const nextKey = () => `pending-${++counter}`;

/**
 * The files waiting to be sent with a Comment, an Entry or notes. A file is imported into the
 * store at once (a pasted screenshot has no other home); the chip shows its picture and name while
 * that runs. A file over 25 MB never leaves the chip: it shows the error and is not sent.
 * A copied Comment's or Entry's files come back by hash, with no upload.
 */
export class PendingFiles {
  items = $state<PendingItem[]>([]);
  readonly #deps: PendingDeps;
  #inflight = new Set<Promise<void>>();

  /**
   * The chips as they stand, read without subscribing. Every mutator below reads before it writes;
   * called from an `$effect` (reset on open) a tracked read would make the effect depend on what it
   * writes and loop (`effect_update_depth_exceeded`).
   */
  #now(): PendingItem[] {
    return untrack(() => this.items);
  }

  constructor(deps: PendingDeps = realDeps) {
    this.#deps = deps;
  }

  /** The staged files to hand to the create or edit command. Failed and still-importing ones are not in it. */
  get ready(): StagedFile[] {
    return this.items.flatMap((i) => (i.state === 'ready' && i.staged ? [i.staged] : []));
  }

  get busy(): boolean {
    return this.items.some((i) => i.state === 'importing');
  }

  /** Whether there is a file that will be sent (importing or ready): "text is optional" depends on it. */
  get hasFiles(): boolean {
    return this.items.some((i) => i.state !== 'error');
  }

  get hasErrors(): boolean {
    return this.items.some((i) => i.state === 'error');
  }

  /** Resolves once nothing is importing any more. */
  async settled(): Promise<void> {
    while (this.#inflight.size > 0) await Promise.all([...this.#inflight]);
  }

  /** Opens the system picker through the adapter and adds what was chosen. */
  async pick(kind: PickKind = 'any'): Promise<void> {
    this.add(await this.#deps.pick(kind));
  }

  add(sources: FileSource[]): void {
    for (const source of sources) {
      const item: PendingItem =
        source.kind === 'file'
          ? {
              key: nextKey(),
              name: source.file.name || 'file',
              size: source.file.size,
              mime: source.file.type || null,
              state: 'importing',
              staged: null,
              error: null,
              preview: this.#deps.makePreview(source.file),
            }
          : {
              key: nextKey(),
              name: source.name,
              size: source.size,
              mime: null,
              state: 'importing',
              staged: null,
              error: null,
              preview: null,
            };
      if (item.size !== null && item.size > ATTACHMENT_MAX_BYTES) {
        this.items = [...this.#now(), { ...item, state: 'error', error: OVER_LIMIT }];
        continue;
      }
      this.items = [...this.#now(), item];
      const job = this.#run(item, source);
      this.#inflight.add(job);
      void job.finally(() => this.#inflight.delete(job));
    }
  }

  /** Files of another Comment or Entry, copied with it: the same stored files, no upload. */
  addCopied(files: CopiedFile[]): void {
    for (const f of files) {
      if (this.#now().some((i) => i.staged?.sha256 === f.sha256)) {
        notify('Already attached');
        continue;
      }
      this.items = [
        ...this.#now(),
        {
          key: nextKey(),
          name: f.name,
          size: f.size,
          mime: f.mime,
          state: 'ready',
          staged: stagedOf(f),
          error: null,
          preview: null,
        },
      ];
    }
  }

  remove(key: string): void {
    const gone = this.#now().find((i) => i.key === key);
    if (gone?.preview) this.#deps.freePreview(gone.preview);
    this.items = this.#now().filter((i) => i.key !== key);
  }

  /**
   * The chips for these keys could not be sent: each shows `message` until ✕ and is no longer
   * `ready`, so nothing that reacts to `ready` retries it by itself.
   */
  fail(keys: string[], message: string): void {
    this.items = this.#now().map((i) =>
      keys.includes(i.key) ? { ...i, state: 'error', error: message } : i,
    );
  }

  /** The chips that are ready, with their keys (`ready` has only the staged files). */
  get readyItems(): PendingItem[] {
    return this.items.filter((i) => i.state === 'ready' && i.staged);
  }

  /** Forgets every chip (sent, or the composer was cleared). */
  clear(): void {
    for (const i of this.#now()) if (i.preview) this.#deps.freePreview(i.preview);
    this.items = [];
  }

  async #run(item: PendingItem, source: FileSource): Promise<void> {
    try {
      const staged =
        source.kind === 'file'
          ? await this.#deps.importFile(source.file)
          : await this.#deps.importPath(source.path);
      this.#update(item.key, (i) => {
        if (this.#now().some((o) => o.key !== i.key && o.staged?.sha256 === staged.sha256)) {
          notify('Already attached');
          return null;
        }
        return { ...i, state: 'ready', staged, size: staged.size, name: i.name || staged.name };
      });
    } catch (e) {
      this.#update(item.key, (i) => ({ ...i, state: 'error', error: importErrorText(e) }));
    }
  }

  /** Changes one item if it is still there; `null` drops it (a duplicate of a file already listed). */
  #update(key: string, change: (i: PendingItem) => PendingItem | null): void {
    const at = this.#now().findIndex((i) => i.key === key);
    if (at < 0) return;
    const next = change(this.#now()[at] as PendingItem);
    if (next === null) {
      this.remove(key);
      return;
    }
    this.items = this.#now().map((i, n) => (n === at ? next : i));
  }
}

/** The picture a chip shows: the file itself while importing, then the stored thumbnail. */
export function chipPicture(item: PendingItem): string | null {
  if (item.staged?.thumb) return attachmentUrl(item.staged.sha256, true);
  return item.preview;
}
