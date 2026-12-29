/**
 * How an Entry the writing box made is removed: `discard` deletes it with an Undo toast (the text
 * was cleared), `drop` deletes it quietly (a picked task took the text as a comment, so the text
 * must not come back as a second copy). The box hands both to the composer.
 */
export interface EntryRemovalEffects {
  deleteEntry: (id: string) => Promise<unknown>;
  restoreEntry: (id: string, undo: true) => Promise<unknown>;
  invalidate: () => Promise<unknown>;
  notifyUndo: (message: string, undo: () => void) => void;
}

export function entryRemoval(fx: EntryRemovalEffects) {
  return {
    discard: async (id: string): Promise<void> => {
      await fx.deleteEntry(id);
      fx.notifyUndo('Entry discarded', () => {
        void fx.restoreEntry(id, true).then(fx.invalidate);
      });
    },
    drop: async (id: string): Promise<void> => {
      await fx.deleteEntry(id);
    },
  };
}
