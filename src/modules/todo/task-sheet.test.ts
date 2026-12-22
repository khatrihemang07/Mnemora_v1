import { describe, expect, it, vi } from 'vitest';

vi.stubGlobal('document', { activeElement: null });
vi.stubGlobal('HTMLElement', class {});
vi.mock('../../lib/router/url-param', () => ({
  urlParam: { get: vi.fn(() => null), set: vi.fn(), delete: vi.fn() },
}));

import { urlParam } from '../../lib/router/url-param';
import { taskSheet } from './task-sheet.svelte';

describe('taskSheet.via', () => {
  it('opens from a list by default', () => {
    taskSheet.open('a');
    expect(taskSheet.via).toBe('list');
  });

  it('remembers a Task opened from inside the modal', () => {
    taskSheet.open('b', 'modal');
    expect(taskSheet.via).toBe('modal');
  });

  it('openToComment passes where it came from', () => {
    taskSheet.openToComment('c', 'modal');
    expect(taskSheet.via).toBe('modal');
  });
});

describe('taskSheet.guard: leaving the open Task', () => {
  const asked = async (answer: boolean, leave: () => void) => {
    vi.mocked(urlParam.get).mockReturnValue('open');
    vi.mocked(urlParam.set).mockClear();
    taskSheet.guard = () => Promise.resolve(answer);
    leave();
    await new Promise((r) => setTimeout(r, 0));
    taskSheet.guard = null;
  };

  it('stays on the Task when the user keeps editing', async () => {
    await asked(false, () => taskSheet.open('next', 'modal'));
    await asked(false, () => taskSheet.switchTo('next'));
    expect(urlParam.set).not.toHaveBeenCalled();
  });

  it('does not remember a refused move', async () => {
    taskSheet.wantsComment = false;
    await asked(false, () => taskSheet.openToComment('next'));
    expect(taskSheet.wantsComment).toBe(false);
    expect(taskSheet.lastId).not.toBe('next');
  });

  it('goes on to where the user was going once the Task may be left', async () => {
    await asked(true, () => taskSheet.open('parent', 'modal'));
    expect(urlParam.set).toHaveBeenCalledWith('task', 'parent', true);
    await asked(true, () => taskSheet.switchTo('sibling'));
    expect(urlParam.set).toHaveBeenCalledWith('task', 'sibling', true);
  });

  it('moves at once when there is nothing to ask about', () => {
    vi.mocked(urlParam.set).mockClear();
    taskSheet.guard = () => true;
    taskSheet.open('now');
    expect(urlParam.set).toHaveBeenCalled();
    taskSheet.guard = null;
  });
});

describe('taskSheet.leaveFor: a link out of the modal', () => {
  const tick = () => new Promise((r) => setTimeout(r, 0));

  it('just goes when no Task is open', () => {
    vi.mocked(urlParam.get).mockReturnValue(null);
    const go = vi.fn();
    taskSheet.leaveFor(go);
    expect(go).toHaveBeenCalled();
  });

  it('closes the Task, then goes, once it may be left', async () => {
    vi.mocked(urlParam.get).mockReturnValue('open');
    vi.stubGlobal('history', { back: vi.fn() });
    const seen: string[] = [];
    vi.mocked(urlParam.delete).mockImplementation(() => void seen.push('closed'));
    taskSheet.guard = () => Promise.resolve(true);
    taskSheet.leaveFor(() => seen.push('went'));
    await tick();
    taskSheet.guard = null;
    expect(seen.at(-1)).toBe('went');
    expect(taskSheet.closingNow).toBe(true);
  });

  it('goes nowhere when the user keeps editing', async () => {
    vi.mocked(urlParam.get).mockReturnValue('open');
    const go = vi.fn();
    taskSheet.guard = () => Promise.resolve(false);
    taskSheet.leaveFor(go);
    await tick();
    taskSheet.guard = null;
    expect(go).not.toHaveBeenCalled();
  });
});
