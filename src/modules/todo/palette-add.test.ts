import { beforeEach, describe, expect, it, vi } from 'vitest';

const seam = vi.hoisted(() => ({
  phone: false,
  createTask: vi.fn(async () => ({ id: 't', title: 'x', list_id: null })),
  notifyError: vi.fn(),
  spans: [] as { start: number; end: number; kind: string; key: string }[],
}));

vi.mock('../../lib/viewport.svelte', () => ({
  viewport: {
    get isPhone() {
      return seam.phone;
    },
  },
}));
vi.mock('../../lib/ui/toast', () => ({ notify: vi.fn(), notifyError: seam.notifyError }));
vi.mock('../../lib/ipc/query-client', () => ({ queryClient: {} }));
vi.mock('./clock.svelte', () => ({ todoClock: { today: '2026-12-22' } }));
vi.mock('./prefs.svelte', () => ({ todoPrefs: { parseDates: true, timeFormat: '24h' } }));
vi.mock('./task-actions', () => ({ announceTaskAdded: vi.fn() }));
vi.mock('./task-sheet.svelte', () => ({ taskSheet: { open: vi.fn() } }));
vi.mock('./queries', () => ({
  createList: vi.fn(),
  createTask: seam.createTask,
  invalidateTodo: vi.fn(),
  listsQuery: vi.fn(),
  // As Rust does: the winning words cut out, or the whole text when nothing would be left.
  parseCapture: vi.fn(async (text: string) => ({
    title: text,
    spans: seam.spans,
    alternatives: [],
    ignored: [],
    date: null,
    time: null,
    repeat: null,
    priority: 2,
    list_id: null,
    new_list: null,
  })),
}));

import { addTaskFromPalette } from './palette-add';

describe('addTaskFromPalette', () => {
  beforeEach(() => {
    seam.createTask.mockClear();
    seam.notifyError.mockClear();
    seam.phone = false;
    seam.spans = [{ start: 0, end: 2, kind: 'prio', key: 'prio:p2' }];
  });

  it('adds nothing for a name of recognised words alone, and says why', async () => {
    await addTaskFromPalette('p2');
    expect(seam.createTask).not.toHaveBeenCalled();
    expect(seam.notifyError).toHaveBeenCalledWith('A Task needs a name');
  });

  it('adds a name with words of its own', async () => {
    seam.spans = [{ start: 5, end: 7, kind: 'prio', key: 'prio:p2' }];
    await addTaskFromPalette('call p2');
    expect(seam.createTask).toHaveBeenCalled();
  });

  it('leaves the phone as it was', async () => {
    seam.phone = true;
    await addTaskFromPalette('p2');
    expect(seam.createTask).toHaveBeenCalled();
  });
});
