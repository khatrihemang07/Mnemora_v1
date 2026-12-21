import { beforeEach, describe, expect, it, vi } from 'vitest';

const list = vi.hoisted(() => vi.fn());
vi.mock('../ipc/bindings', () => ({ commands: { attachmentList: list } }));

import { attachmentsKey, loadOwnerAttachments } from './load';

const row = (owner: string, name: string) => ({ owner_id: owner, name });

beforeEach(() => list.mockReset());

describe('loadOwnerAttachments', () => {
  it('asks once for every owner of one kind that asks in the same moment', async () => {
    list.mockResolvedValue({
      status: 'ok',
      data: [row('e1', 'a'), row('e1', 'b'), row('e3', 'c')],
    });
    const [one, two, three] = await Promise.all([
      loadOwnerAttachments({ kind: 'entry', id: 'e1' }),
      loadOwnerAttachments({ kind: 'entry', id: 'e2' }),
      loadOwnerAttachments({ kind: 'entry', id: 'e3' }),
    ]);
    expect(list).toHaveBeenCalledTimes(1);
    expect(list).toHaveBeenCalledWith('entry', ['e1', 'e2', 'e3']);
    expect(one.map((r) => r.name)).toEqual(['a', 'b']);
    expect(two).toEqual([]);
    expect(three.map((r) => r.name)).toEqual(['c']);
  });

  it('keeps kinds apart and asks again later', async () => {
    list.mockResolvedValue({ status: 'ok', data: [] });
    await Promise.all([
      loadOwnerAttachments({ kind: 'comment', id: 'c1' }),
      loadOwnerAttachments({ kind: 'entry', id: 'e1' }),
    ]);
    expect(list).toHaveBeenCalledTimes(2);
    await loadOwnerAttachments({ kind: 'comment', id: 'c1' });
    expect(list).toHaveBeenCalledTimes(3);
  });
});

describe('attachmentsKey', () => {
  it('sits under the owner Module so its invalidation reloads the files', () => {
    expect(attachmentsKey('entry', 'e1')[0]).toBe('journal');
    expect(attachmentsKey('comment', 'c1')[0]).toBe('todo');
    expect(attachmentsKey('task_notes', 't1')[0]).toBe('todo');
  });
});
