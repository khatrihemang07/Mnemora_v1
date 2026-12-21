import { describe, expect, it } from 'vitest';
import type { Attachment } from './bindings';
import { createAttachmentsMock } from './mock-attachments';

function setup() {
  const bodies = new Map<string, string>();
  const mock = createAttachmentsMock({
    todo: {
      handle: (cmd, a) => {
        const id = String(a.id ?? 'c1');
        if (cmd === 'todo_comment_add') bodies.set('c1', String(a.body));
        if (cmd === 'todo_comment_edit') bodies.set(id, String(a.body));
        return { id: 'c1', body: bodies.get('c1') };
      },
      commentBody: (id) => bodies.get(id),
    },
    journal: { handle: () => ({ id: 'e1' }), bodyOf: () => '' },
  });
  const a = mock.seedFile('a', 'a.png', 'image/png', 10, 'data:x');
  const b = mock.seedFile('b', 'b.pdf', 'application/pdf', 20, 'data:y');
  const gone = mock.seedFile('c', 'c.png', 'image/png', 30, 'data:z', false);
  const list = (kind: string, id: string) =>
    mock.handle('attachment_list', { ownerKind: kind, ownerIds: [id] }) as Attachment[];
  return { mock, a, b, gone, list };
}

describe('Attachments mock', () => {
  it('makes a Comment of files alone, lists them in order, and reports a missing file', () => {
    const { mock, a, b, gone, list } = setup();
    mock.handle('todo_comment_add_with_files', { taskId: 't1', body: '', files: [a, b, gone] });
    const rows = list('comment', 'c1');
    expect(rows.map((r) => r.name)).toEqual(['a.png', 'b.pdf', 'c.png']);
    expect(rows.map((r) => r.file_present)).toEqual([true, true, false]);
    expect(rows[2]?.thumb_present).toBe(true);
  });

  it('refuses a Comment with neither text nor a file', () => {
    const { mock } = setup();
    expect(() =>
      mock.handle('todo_comment_add_with_files', { taskId: 't1', body: ' ', files: [] }),
    ).toThrow();
  });

  it('keeps the last file of a text-less Comment, but not of one with text', () => {
    const { mock, a, list } = setup();
    mock.handle('todo_comment_add_with_files', { taskId: 't1', body: '', files: [a] });
    const [only] = list('comment', 'c1');
    expect(() => mock.handle('attachment_remove', { id: only?.id })).toThrow(
      /needs text or a file/,
    );
    mock.handle('todo_comment_edit_with_files', {
      id: 'c1',
      body: 'now text',
      add: [],
      remove: [],
    });
    mock.handle('attachment_remove', { id: only?.id });
    expect(list('comment', 'c1')).toEqual([]);
  });

  it('restores a removed file (Undo) and applies add and remove together on an edit', () => {
    const { mock, a, b, list } = setup();
    mock.handle('todo_comment_add_with_files', { taskId: 't1', body: 'hi', files: [a] });
    const [first] = list('comment', 'c1');
    mock.handle('attachment_remove', { id: first?.id });
    expect(list('comment', 'c1')).toEqual([]);
    mock.handle('attachment_restore', { id: first?.id, undo: true });
    expect(list('comment', 'c1')).toHaveLength(1);
    mock.handle('todo_comment_edit_with_files', {
      id: 'c1',
      body: 'hi',
      add: [b],
      remove: [first?.id],
    });
    expect(list('comment', 'c1').map((r) => r.name)).toEqual(['b.pdf']);
  });

  it('attaches and removes Task notes files with no text rule', () => {
    const { mock, a, list } = setup();
    mock.handle('todo_task_change_notes_files', { taskId: 't1', add: [a], remove: [] });
    const [row] = list('task_notes', 't1');
    expect(row?.name).toBe('a.png');
    mock.handle('todo_task_change_notes_files', { taskId: 't1', add: [], remove: [row?.id] });
    expect(list('task_notes', 't1')).toEqual([]);
  });

  it('lets a missing file arrive, and tells the screens', () => {
    const { mock, gone, list } = setup();
    let told = 0;
    mock.onArrive = () => told++;
    mock.handle('todo_task_change_notes_files', { taskId: 't1', add: [gone], remove: [] });
    expect(list('task_notes', 't1')[0]?.file_present).toBe(false);
    mock.arrive(gone.sha256);
    expect(told).toBe(1);
    expect(list('task_notes', 't1')[0]?.file_present).toBe(true);
  });
});
