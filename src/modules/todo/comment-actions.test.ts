import { beforeEach, describe, expect, it, vi } from 'vitest';

const mocks = vi.hoisted(() => ({
  editComment: vi.fn(),
  addComment: vi.fn(),
  notifyError: vi.fn(),
}));
vi.mock('./queries', () => ({
  addComment: mocks.addComment,
  editComment: mocks.editComment,
  deleteComment: vi.fn(),
  restoreComment: vi.fn(),
  invalidateTodo: vi.fn(),
}));
vi.mock('../../lib/ui/toast', () => ({ notifyError: mocks.notifyError, notifyUndo: vi.fn() }));

import { postComment, saveCommentEdit } from './comment-actions';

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
