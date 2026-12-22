import { describe, expect, it, vi } from 'vitest';
import { keptStorage, restoreDrafts } from './kept-drafts';

function memory(entries: Record<string, string> = {}) {
  const map = new Map(Object.entries(entries));
  return {
    map,
    get length() {
      return map.size;
    },
    key: (i: number) => [...map.keys()][i] ?? null,
    getItem: (k: string) => map.get(k) ?? null,
    setItem: (k: string, v: string) => void map.set(k, v),
    removeItem: (k: string) => void map.delete(k),
  };
}

describe('keptStorage', () => {
  it('hands every write to the file as it is made', () => {
    const keep = vi.fn();
    const storage = keptStorage(memory(), keep);
    storage.setItem('todo.draft.a', 'text');
    storage.removeItem('todo.draft.a');
    expect(keep.mock.calls).toEqual([
      ['todo.draft.a', 'text'],
      ['todo.draft.a', null],
    ]);
    expect(storage.getItem('todo.draft.a')).toBeNull();
  });

  it('still hands it on when the storage fails', () => {
    const keep = vi.fn();
    const full = {
      ...memory(),
      setItem: () => {
        throw new Error('full');
      },
    };
    // The caller (`taskDrafts`) swallows the failure.
    expect(() => keptStorage(full, keep).setItem('todo.draft.a', 'text')).toThrow('full');
    expect(keep).toHaveBeenCalledWith('todo.draft.a', 'text');
  });
});

describe('restoreDrafts', () => {
  const before = { 'todo.draft.a': 'old', 'todo.draft.gone': 'discarded', 'core.other': 'x' };

  it('makes the drafts what the file says, leaving everything else', () => {
    const storage = memory(before);
    restoreDrafts(storage, { 'todo.draft.a': 'new', 'todo.draft.b': 'late' });
    expect(Object.fromEntries(storage.map)).toEqual({
      'todo.draft.a': 'new',
      'todo.draft.b': 'late',
      'core.other': 'x',
    });
  });

  it('keeps what is there when no file was ever written', () => {
    const storage = memory(before);
    restoreDrafts(storage, null);
    expect(Object.fromEntries(storage.map)).toEqual(before);
  });
});
