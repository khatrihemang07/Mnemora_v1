import { describe, expect, it } from 'vitest';
import { taskDrafts } from './task-draft';

const memory = () => {
  const map = new Map<string, string>();
  return {
    getItem: (k: string) => map.get(k) ?? null,
    setItem: (k: string, v: string) => void map.set(k, v),
    removeItem: (k: string) => void map.delete(k),
  };
};
const draft = {
  text: { title: 'Pay the rent', notes: 'IBAN' },
  base: { title: 'Pay rent', notes: '' },
};

describe('taskDrafts', () => {
  it('gives back both the title and the notes, and what they were edited from', () => {
    const storage = memory();
    taskDrafts(storage).keep('a', draft);
    expect(taskDrafts(storage).read('a')).toEqual(draft);
    expect(taskDrafts(storage).read('b')).toBeNull();
  });

  it('forgets a draft once it is dropped', () => {
    const drafts = taskDrafts(memory());
    drafts.keep('a', draft);
    drafts.drop('a');
    expect(drafts.read('a')).toBeNull();
  });

  it('ignores a value that is not a draft', () => {
    const storage = memory();
    storage.setItem('todo.draft.a', '{"text":1}');
    storage.setItem('todo.draft.b', 'nonsense');
    expect(taskDrafts(storage).read('a')).toBeNull();
    expect(taskDrafts(storage).read('b')).toBeNull();
  });

  it('never throws when the storage is full or missing', () => {
    const broken = taskDrafts({
      getItem: () => {
        throw new Error('no storage');
      },
      setItem: () => {
        throw new Error('full');
      },
      removeItem: () => {
        throw new Error('no storage');
      },
    });
    expect(() => broken.keep('a', draft)).not.toThrow();
    expect(broken.read('a')).toBeNull();
    expect(() => broken.drop('a')).not.toThrow();
  });
});
