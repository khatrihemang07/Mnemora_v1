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
const subjects: (string | undefined)[] = [];
const rawMessages: unknown[] = [];
const added: { message: unknown; label: string; onClick: () => void }[] = [];
let manyOf: ((n: number, where: string | null) => string) | undefined;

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
  reorderTask: vi.fn(async (id: string) => ({
    id,
    due_date: '2026-10-22',
    due_time: null,
    repeat_freq: null,
  })),
  restoreTask: vi.fn(),
  restoreWhen: vi.fn(async (changes: unknown) => {
    calls.push(`restore ${JSON.stringify(changes)}`);
    return [];
  }),
  setPriority: vi.fn(),
  setWhen: vi.fn(async (id: string, date: string | null, time: string | null) => ({
    id,
    due_date: date,
    due_time: time,
    repeat_freq: null,
    repeat_every: null,
    repeat_days: null,
    repeat_mode: null,
  })),
  skipTask: vi.fn(),
  wontDo: vi.fn(),
}));
vi.mock('../../lib/ui/toast', () => ({
  notifyAction: vi.fn((message: unknown, label: string, onClick: () => void) =>
    added.push({ message, label, onClick }),
  ),
  notify: vi.fn((m: string) => calls.push(`notify ${m}`)),
  notifyError: vi.fn((m: string) => calls.push(`error ${m}`)),
  notifyUndo: vi.fn(
    (
      m: string | (string | { link: string })[],
      undo: () => void,
      opts?: {
        group?: string;
        many?: (n: number, w: string | null) => string;
        where?: string;
        subject?: string;
      },
    ) => {
      rawMessages.push(m);
      subjects.push(opts?.subject);
      messages.push(
        typeof m === 'string' ? m : m.map((p) => (typeof p === 'string' ? p : p.link)).join(''),
      );
      undos.push(undo);
      if (opts?.group) groups.push(opts.group);
      manyOf = opts?.many;
    },
  ),
}));
const viewport = vi.hoisted(() => ({ isPhone: false }));
vi.mock('../../lib/viewport.svelte', () => ({ viewport }));
vi.mock('../../lib/haptic', () => ({ lightTick: vi.fn() }));
vi.mock('./clock.svelte', () => ({ todoClock: { today: '2026-10-21' } }));
vi.mock('./prefs.svelte', () => ({ todoPrefs: {} }));
vi.mock('./task-sheet.svelte', () => ({ taskSheet: { open: vi.fn() } }));
vi.mock('./steps-prompt.svelte', () => ({ stepsPrompt: { ask: vi.fn() } }));

import {
  announceTaskAdded,
  announceWhenChange,
  completeNow,
  placeTask,
  rescheduleOverdue,
  setTaskWhen,
  tickAllAndComplete,
} from './task-actions';

const task = (notes: string): Task =>
  ({ id: 't1', title: 'Pack', notes, state: 'open', repeat_freq: null }) as Task;

beforeEach(() => {
  undos.length = 0;
  calls.length = 0;
  groups.length = 0;
  messages.length = 0;
  cascaded = 0;
  viewport.isPhone = false;
  manyOf = undefined;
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

const late = (id: string): Task =>
  ({
    id,
    title: id,
    state: 'open',
    due_date: '2026-10-10',
    due_time: '08:00',
    repeat_freq: null,
    repeat_every: null,
    repeat_days: null,
    repeat_mode: null,
  }) as Task;

describe('Reschedule', () => {
  it('on the phone moves the Overdue Tasks and says where, with no Undo', async () => {
    viewport.isPhone = true;
    await rescheduleOverdue({ date: '2026-12-15', time: '09:30', repeat: null }, [late('a')]);
    expect(calls).toEqual(['overdue 2026-12-15 09:30 null', 'notify Scheduled for Tue 15 Dec.']);
    expect(undos).toHaveLength(0);
  });

  it('on the phone says the date was removed for No date', async () => {
    viewport.isPhone = true;
    await rescheduleOverdue({ date: null, time: null, repeat: null });
    expect(calls).toEqual(['overdue null null null', 'notify Date removed.']);
  });

  it('on the desktop offers Undo that puts every Task back', async () => {
    await rescheduleOverdue({ date: '2026-10-21', time: null, repeat: null }, [
      late('a'),
      late('b'),
    ]);
    expect(messages).toEqual(['2 tasks rescheduled to Today']);
    expect(calls).toEqual(['overdue 2026-10-21 null null']);
    calls.length = 0;
    undos[0]?.();
    await vi.waitFor(() => expect(calls).toHaveLength(1));
    const [back] = calls;
    expect(JSON.parse((back as string).slice('restore '.length))).toEqual([
      { id: 'a', due_date: '2026-10-10', due_time: '08:00', repeat: null },
      { id: 'b', due_date: '2026-10-10', due_time: '08:00', repeat: null },
    ]);
  });

  it('passes a picked Repeat on', async () => {
    const repeat = { freq: 'day', every: 3, mode: 'fixed' } as never;
    await rescheduleOverdue({ date: '2026-12-15', time: null, repeat });
    expect(calls[0]).toBe(`overdue 2026-12-15 null ${JSON.stringify(repeat)}`);
  });

  it('says the day Rust settled on when only a time or Repeat was picked', async () => {
    viewport.isPhone = true;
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

describe('setTaskWhen', () => {
  const dated = (over: Partial<Task> = {}): Task =>
    ({
      ...late('t1'),
      repeat_freq: 'week',
      repeat_every: 1,
      repeat_days: null,
      repeat_mode: 'fixed',
      ...over,
    }) as Task;

  it('on the desktop says the new day and offers a mergeable Undo', async () => {
    await setTaskWhen(dated(), '2026-10-22', '08:00', null);
    expect(messages).toEqual(['Date updated to Tomorrow']);
    expect(groups).toEqual(['when']);
    expect(manyOf?.(3, null)).toBe('3 dates updated');
    expect(manyOf?.(3, 'Tomorrow')).toBe('3 dates updated to Tomorrow');
  });

  it('says Date removed when the date is cleared', async () => {
    await setTaskWhen(dated(), null, null, null);
    expect(messages).toEqual(['Date removed']);
  });

  it('Undo restores the old date, time and Repeat exactly', async () => {
    const before = dated();
    await setTaskWhen(before, '2026-10-22', null, null);
    calls.length = 0;
    undos[0]?.();
    await vi.waitFor(() => expect(calls).toHaveLength(1));
    expect(calls[0]).toBe(
      `restore ${JSON.stringify([
        {
          id: 't1',
          due_date: '2026-10-10',
          due_time: '08:00',
          repeat: { freq: 'week', every: 1, days: null, mode: 'fixed' },
        },
      ])}`,
    );
  });

  it('shows nothing on the phone, as before', async () => {
    viewport.isPhone = true;
    await setTaskWhen(dated(), '2026-10-22', '08:00', null);
    expect(messages).toEqual([]);
  });

  it('shows nothing when the date did not change', async () => {
    await setTaskWhen(dated({ repeat_freq: null }), '2026-10-10', '08:00', null);
    expect(messages).toEqual([]);
  });
});

describe('announceWhenChange', () => {
  const t = (over: Partial<Task>): Task =>
    ({ id: 't1', due_date: '2026-10-10', due_time: null, repeat_freq: null, ...over }) as Task;

  it('says the new day when Quick edit moved the date', () => {
    announceWhenChange(t({}), t({ due_date: '2026-10-22' }));
    expect(messages).toEqual(['Date updated to Tomorrow']);
  });

  it('stays quiet when only the title changed', () => {
    announceWhenChange(t({}), t({}));
    expect(messages).toEqual([]);
  });

  it('underlines the date and counts per Task, so changing one Task twice stays one toast', () => {
    announceWhenChange(t({}), t({ due_date: '2026-10-22' }));
    expect(rawMessages.at(-1)).toEqual(['Date updated to ', { link: 'Tomorrow' }]);
    expect(subjects.at(-1)).toBe('t1');
  });
});

describe('announceTaskAdded', () => {
  it('underlines the List name as a link that opens the List, and Open opens the Task', () => {
    added.length = 0;
    const open = vi.fn();
    const openList = vi.fn();
    announceTaskAdded({ id: 'n1', list_id: 'l1' }, 'Home', open, openList);
    const { message, label, onClick } = added[0] as (typeof added)[number];
    expect(label).toBe('Open');
    const parts = message as [string, { link: string; onClick: () => void }];
    expect(parts[0]).toBe('Task added to ');
    expect(parts[1].link).toBe('Home');
    parts[1].onClick();
    expect(openList).toHaveBeenCalledWith({ kind: 'list', id: 'l1' });
    onClick();
    expect(open).toHaveBeenCalledWith('n1');
  });

  it('opens the Inbox view for a Task with no List', () => {
    added.length = 0;
    const openList = vi.fn();
    announceTaskAdded({ id: 'n1', list_id: null }, 'Inbox', vi.fn(), openList);
    const parts = added[0]?.message as [string, { onClick: () => void }];
    parts[1].onClick();
    expect(openList).toHaveBeenCalledWith({ kind: 'smart', id: 'inbox' });
  });
});

describe('placeTask', () => {
  it('says "Date updated" when a drop into a day group moved the date', async () => {
    const t = { id: 't1', due_date: '2026-10-10', due_time: null, repeat_freq: null } as Task;
    await placeTask(t, { before: null, after: null, adopt: [] });
    expect(messages).toEqual(['Date updated to Tomorrow']);
  });
});
