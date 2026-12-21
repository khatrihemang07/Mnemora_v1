import { describe, expect, it, vi } from 'vitest';

vi.stubGlobal('document', { activeElement: null });
vi.stubGlobal('HTMLElement', class {});
vi.mock('../../lib/router/url-param', () => ({
  urlParam: { get: vi.fn(() => null), set: vi.fn() },
}));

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
