import { beforeEach, describe, expect, it, vi } from 'vitest';

const mocks = vi.hoisted(() => ({
  editComment: vi.fn(),
  addComment: vi.fn(),
  notifyError: vi.fn(),
  notifyUndo: vi.fn(),
  deleteComment: vi.fn(),
  restoreComment: vi.fn(),
  invalidateTodo: vi.fn(),
}));
vi.mock('./queries', () => ({
  addComment: mocks.addComment,
  editComment: mocks.editComment,
  deleteComment: mocks.deleteComment,
  restoreComment: mocks.restoreComment,
  invalidateTodo: mocks.invalidateTodo,
}));
vi.mock('../../lib/ui/toast', () => ({
  notifyError: mocks.notifyError,
  notifyUndo: mocks.notifyUndo,
}));

import type { Comment } from '../../lib/ipc/bindings';
import { deleteCommentWithUndo, postComment, saveCommentEdit } from './comment-actions';

beforeEach(() => vi.clearAllMocks());

describe('saveCommentEdit', () => {
  it('says true once saved', async () => {
    mocks.editComment.mockResolvedValue(undefined);
    expect(await saveCommentEdit('c1', 'text')).toBe(true);
    expect(mocks.notifyError).not.toHaveBeenCalled();
  });

  it('says false and shows the reason when it fails, so the caller keeps the text', async () => {
    mocks.editComment.mockRejectedValue(new Error('offline'));
    expect(await saveCommentEdit('c1', 'text')).toBe(false);
    expect(mocks.notifyError).toHaveBeenCalledOnce();
  });
});

describe('postComment', () => {
  it('says false when it fails', async () => {
    mocks.addComment.mockRejectedValue(new Error('offline'));
    expect(await postComment('t1', 'hi')).toBe(false);
  });
});

describe('deleteCommentWithUndo', () => {
  const comment = (id: string) => ({ id }) as Comment;
  const undoOf = (call: number) => mocks.notifyUndo.mock.calls[call]?.[1] as () => void;

  it('Undo restores the very Comment it was shown for, then reloads', async () => {
    mocks.deleteComment.mockResolvedValue(undefined);
    mocks.restoreComment.mockResolvedValue(undefined);
    await deleteCommentWithUndo(comment('c1'));
    await deleteCommentWithUndo(comment('c2'));
    mocks.invalidateTodo.mockClear();
    undoOf(0)();
    await vi.waitFor(() => expect(mocks.invalidateTodo).toHaveBeenCalledOnce());
    expect(mocks.restoreComment).toHaveBeenCalledWith('c1', true);
  });

  it('reloads and says so when the restore fails', async () => {
    mocks.deleteComment.mockResolvedValue(undefined);
    mocks.restoreComment.mockRejectedValue(new Error('gone'));
    await deleteCommentWithUndo(comment('c1'));
    mocks.invalidateTodo.mockClear();
    undoOf(0)();
    await vi.waitFor(() => expect(mocks.notifyError).toHaveBeenCalledOnce());
    await vi.waitFor(() => expect(mocks.invalidateTodo).toHaveBeenCalledOnce());
  });

  it('offers no Undo when the delete failed', async () => {
    mocks.deleteComment.mockRejectedValue(new Error('nope'));
    await deleteCommentWithUndo(comment('c1'));
    expect(mocks.notifyUndo).not.toHaveBeenCalled();
  });
});
