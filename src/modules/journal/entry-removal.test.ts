import { describe, expect, it } from 'vitest';
import { entryRemoval } from './entry-removal';

function setup() {
  const calls: string[] = [];
  const removal = entryRemoval({
    deleteEntry: async (id) => void calls.push(`delete:${id}`),
    restoreEntry: async (id) => void calls.push(`restore:${id}`),
    invalidate: async () => void calls.push('invalidate'),
    notifyUndo: (message, undo) => {
      calls.push(`notify:${message}`);
      undo();
    },
  });
  return { removal, calls };
}

describe('entry removal wiring (what the writing box hands to the composer)', () => {
  it('drop removes the Entry quietly: no toast, no Undo', async () => {
    const { removal, calls } = setup();
    await removal.drop('e1');
    expect(calls).toEqual(['delete:e1']);
  });

  it('discard removes the Entry and offers an Undo that restores it', async () => {
    const { removal, calls } = setup();
    await removal.discard('e1');
    expect(calls).toEqual(['delete:e1', 'notify:Entry discarded', 'restore:e1', 'invalidate']);
  });
});
