import { afterEach, describe, expect, it } from 'vitest';
import { PendingFiles } from '../../lib/attachments/pending.svelte';
import type { StagedFile } from '../../lib/ipc/bindings';
import type {
  CommentTaskStanding,
  JournalCommentsContribution,
  ModuleContext,
} from '../../lib/router';
import { commentDrafts, parkBox } from './comment-mode';
import { CommentMode } from './comment-mode.svelte';
import { Composer } from './composer';
import { launcher } from './launcher.svelte';
import { journalManifest } from './manifest';
import { newEntry } from './new-entry.svelte';

const task = { id: 't1', title: 'Water the plants' };

function memory() {
  const data = new Map<string, string>();
  return {
    getItem: (k: string) => data.get(k) ?? null,
    setItem: (k: string, v: string) => void data.set(k, v),
    removeItem: (k: string) => void data.delete(k),
  };
}

const todo = {
  openTasks: async () => [],
  standing: async (): Promise<CommentTaskStanding> => ({ state: 'open', title: task.title }),
} as unknown as JournalCommentsContribution;

const fresh = () =>
  new PendingFiles({
    importFile: async (f) => ({ sha256: f.name, name: f.name, size: 1 }) as StagedFile,
    importPath: async () => ({}) as StagedFile,
    pick: async () => [],
    makePreview: () => null,
    freePreview: () => {},
  });

/** The Journal's box with a picked task and a file attached. */
async function box(text: string) {
  const store = memory();
  const mode = new CommentMode<PendingFiles>(() => todo, commentDrafts(store));
  const saved: string[] = [];
  const composer = new Composer({
    create: async () => ({ id: 'e1' }),
    update: async () => {},
    move: async () => {},
    discard: async () => {},
    drop: async () => {},
    attach: async () => {
      saved.push('a Journal line with files');
      return { id: 'e1' };
    },
    setTimer: () => () => {},
    newSessionId: () => 's',
    onError: () => {},
  });
  const pending = fresh();
  pending.add([{ kind: 'file', file: new File(['x'], 'photo.jpg') }]);
  await pending.settled();
  composer.files = pending.ready;
  mode.pick(task, text);
  return { store, mode, composer, pending, saved };
}

describe('the Journal box lets a comment go (New entry sheet, or Todo off)', () => {
  it('keeps no file that leaving could save as a Journal line', async () => {
    const b = await box('half');
    const next = parkBox(b.mode, b.pending, b.composer, 'half', fresh);
    expect(b.mode.commenting).toBe(false);
    expect(next.hasFiles).toBe(false);
    await b.composer.finish();
    expect(b.saved).toEqual([]);
  });

  it('brings the files back with the comment', async () => {
    const b = await box('half');
    parkBox(b.mode, b.pending, b.composer, 'half', fresh);
    expect(await b.mode.restore()).toBe('half');
    expect(b.mode.takeFiles()).toBe(b.pending);
    expect(b.mode.takeFiles()).toBeNull();
  });

  it('brings back a comment that is only a file', async () => {
    const b = await box('');
    parkBox(b.mode, b.pending, b.composer, '', fresh);
    expect(await b.mode.restore()).toBe('');
    expect(b.mode.target).toEqual(task);
    expect(b.mode.takeFiles()).toBe(b.pending);
  });

  it('drops the files of a comment posted or discarded meanwhile', async () => {
    const b = await box('half');
    parkBox(b.mode, b.pending, b.composer, 'half', fresh);
    commentDrafts(b.store).keep(null); // the sheet posted it
    expect(await b.mode.restore()).toBeNull();
    expect(b.mode.takeFiles()).toBeNull();
  });
});

describe('long-press on the Journal tab', () => {
  const ctx = (onJournal: boolean): ModuleContext => ({
    navigate: () => {},
    isActive: (p) => onJournal && p === '/journal',
  });
  const press = (onJournal: boolean) => journalManifest.phoneTab?.onLongPress?.(ctx(onJournal));

  afterEach(() => {
    newEntry.boxCommenting = null;
    newEntry.close();
    launcher.pending = null;
  });

  it('goes to the box on screen that holds a comment, and opens no sheet over it', () => {
    newEntry.boxCommenting = () => true;
    press(true);
    expect(newEntry.open).toBe(false);
    expect(launcher.pending).toBe('focus-composer');
  });

  it('opens the sheet as before from another page, or with no comment in the box', () => {
    newEntry.boxCommenting = () => true;
    press(false);
    expect(newEntry.open).toBe(true);
    newEntry.close();
    newEntry.boxCommenting = () => false;
    press(true);
    expect(newEntry.open).toBe(true);
  });
});
