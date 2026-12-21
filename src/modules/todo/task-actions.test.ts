import { beforeEach, describe, expect, it, vi } from 'vitest';
import type { Task } from '../../lib/ipc/bindings';

// The actions talk to IPC, toasts and runes stores; stand them in so the order of calls is what
// is tested (ADR 0006: no DOM, so the Undo callback is read out of the toast).
const undos: Array<() => void> = [];
const calls: string[] = [];
const groups: string[] = [];
let reopened: Partial<Task> = {};
let cascaded = 0;
const messages: string[] = [];

vi.mock('./queries', () => ({
  completeTask: vi.fn(async (id: string) => ({ task: { id }, occurrence: null, cascaded })),
  reopenCascade: vi.fn(async (id: string) => {
    calls.push(`reopen-cascade ${id}`);
    return {};
  }),
  reopenTask: vi.fn(async (id: string) => {
    calls.push(`reopen ${id}`);
    return reopened;
  }),
  updateTask: vi.fn(async (id: string, title: string, notes: string) => {
    calls.push(`update ${id} ${title} ${JSON.stringify(notes)}`);
    return { id, title, notes };
  }),
  invalidateTodo: vi.fn(async () => {}),
  removeCachedTask: vi.fn(),
  deleteTask: vi.fn(),
  moveOverdue: vi.fn(async (date: string | null, time: string | null, repeat: unknown) => {
    calls.push(`overdue ${date} ${time} ${JSON.stringify(repeat)}`);
    if (date === 'bad') throw new Error('nope');
    if (date === 'none') return { moved: 0, date: null };
    // A time alone is dated by Rust: the answer says which day.
    return { moved: 2, date: date ?? (time ? '2026-10-21' : null) };
  }),
  moveTask: vi.fn(async () => {}),
  reorderTask: vi.fn(),
  restoreTask: vi.fn(),
  restoreWhen: vi.fn(),
  setPriority: vi.fn(),
  setWhen: vi.fn(),
  skipTask: vi.fn(),
  wontDo: vi.fn(),
}));
vi.mock('../../lib/ui/toast', () => ({
  notify: vi.fn((m: string) => calls.push(`notify ${m}`)),
  notifyError: vi.fn((m: string) => calls.push(`error ${m}`)),
  notifyUndo: vi.fn((m: string, undo: () => void, opts?: { group?: string }) => {
    messages.push(m);
    undos.push(undo);
    if (opts?.group) groups.push(opts.group);
  }),
}));
vi.mock('../../lib/viewport.svelte', () => ({ viewport: { isPhone: false } }));
vi.mock('../../lib/haptic', () => ({ lightTick: vi.fn() }));
vi.mock('./clock.svelte', () => ({ todoClock: { today: '2026-10-21' } }));
vi.mock('./prefs.svelte', () => ({ todoPrefs: {} }));
vi.mock('./steps-prompt.svelte', () => ({ stepsPrompt: { ask: vi.fn() } }));

import { completeNow, rescheduleOverdue, tickAllAndComplete } from './task-actions';

const task = (notes: string): Task =>
  ({ id: 't1', title: 'Pack', notes, state: 'open', repeat_freq: null }) as Task;

beforeEach(() => {
  undos.length = 0;
  calls.length = 0;
  groups.length = 0;
  messages.length = 0;
  cascaded = 0;
});

describe('Undo after "Tick all and complete"', () => {
  it('reopens the Task and puts the original notes back', async () => {
    const original = '- [x] tent\n- [ ] stove';
    reopened = { id: 't1', title: 'Pack', notes: '- [x] tent\n- [x] stove' };
    await tickAllAndComplete(task(original));
    expect(calls).toEqual(['update t1 Pack "- [x] tent\\n- [x] stove"']);
    calls.length = 0;
    undos[0]?.();
    await vi.waitFor(() =>
      expect(calls).toEqual(['reopen t1', `update t1 Pack ${JSON.stringify(original)}`]),
    );
  });
});

describe('Reschedule', () => {
  it('moves the Overdue Tasks and says where, with no Undo', async () => {
    await rescheduleOverdue({ date: '2026-12-15', time: '09:30', repeat: null });
    expect(calls).toEqual(['overdue 2026-12-15 09:30 null', 'notify Scheduled for Tue 15 Dec.']);
    expect(undos).toHaveLength(0);
  });

  it('says the date was removed for No date', async () => {
    await rescheduleOverdue({ date: null, time: null, repeat: null });
    expect(calls).toEqual(['overdue null null null', 'notify Date removed.']);
  });

  it('passes a picked Repeat on', async () => {
    const repeat = { freq: 'day', every: 3, mode: 'fixed' } as never;
    await rescheduleOverdue({ date: '2026-12-15', time: null, repeat });
    expect(calls[0]).toBe(`overdue 2026-12-15 null ${JSON.stringify(repeat)}`);
  });

  it('says the day Rust settled on when only a time or Repeat was picked', async () => {
    await rescheduleOverdue({ date: null, time: '18:00', repeat: null });
    expect(calls.at(-1)).toBe('notify Scheduled for Wed 21 Oct.');
  });

  it('says nothing when no Task moved', async () => {
    await rescheduleOverdue({ date: 'none', time: null, repeat: null });
    expect(calls).toEqual(['overdue none null null']);
  });

  it('reports a failure instead of a success toast', async () => {
    await rescheduleOverdue({ date: 'bad', time: null, repeat: null });
    expect(calls.at(-1)).toBe("error Couldn't reschedule the Tasks");
  });
});

describe('Completing a parent', () => {
  it.each([
    [1, 'Completed “Pack” and 1 sub-task'],
    [3, 'Completed “Pack” and 3 sub-tasks'],
  ])('with %i open Sub-task(s) names the Task and the count, never merges', async (n, text) => {
    cascaded = n;
    await completeNow(task(''));
    expect(messages).toEqual([text]);
    expect(groups).toEqual([]);
    undos[0]?.();
    await vi.waitFor(() => expect(calls).toContain('reopen-cascade t1'));
  });

  it('with none is the plain, mergeable toast', async () => {
    await completeNow(task(''));
    expect(messages).toEqual(['Completed “Pack”']);
    expect(groups).toEqual(['complete']);
  });
});
