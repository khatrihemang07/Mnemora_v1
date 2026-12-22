import { describe, expect, it } from 'vitest';
import type { Task } from '../../lib/ipc/bindings';
import {
  deleteShortcutApplies,
  panelRows,
  previewTask,
  stepOrder,
  stepTargets,
  taskMenuGroups,
  titleScrolledOut,
} from './task-modal';

const base = { isOpen: true, repeating: false, skipTo: null, subtask: false };
const ids = (groups: ReturnType<typeof taskMenuGroups>) =>
  groups.map((g) => g.items.map((i) => i.id));

describe('taskMenuGroups, phone', () => {
  it('lists Edit and Move, then Won’t do, Copy and History, then Delete', () => {
    expect(ids(taskMenuGroups(base, 'phone'))).toEqual([
      ['edit', 'move'],
      ['wont', 'copy', 'history'],
      ['delete'],
    ]);
  });

  it('puts the Repeating task group before Won’t do, with its heading', () => {
    const groups = taskMenuGroups({ ...base, repeating: true, skipTo: 'Fri 18 Dec' }, 'phone');
    expect(ids(groups)[1]).toEqual(['complete-one', 'skip', 'stop']);
    expect(groups[1]?.heading).toBe('Repeating task');
    expect(groups[1]?.items[1]?.label).toBe('Skip to Fri 18 Dec');
  });

  it('leaves Skip out when there is no next date, and the group out for a closed Task', () => {
    expect(ids(taskMenuGroups({ ...base, repeating: true }, 'phone'))[1]).toEqual([
      'complete-one',
      'stop',
    ]);
    const closed = taskMenuGroups({ ...base, isOpen: false, repeating: true }, 'phone');
    expect(ids(closed)).toEqual([['edit', 'move'], ['copy', 'history'], ['delete']]);
  });

  it('gives a Sub-task no Move to…', () => {
    expect(ids(taskMenuGroups({ ...base, subtask: true }, 'phone'))[0]).toEqual(['edit']);
  });

  it('keeps the phone’s labels', () => {
    const labels = taskMenuGroups(base, 'phone').flatMap((g) => g.items.map((i) => i.label));
    expect(labels).toEqual([
      'Edit task',
      'Move to…',
      'Won’t do',
      'Copy link to task',
      'View history',
      'Delete task',
    ]);
  });
});

describe('taskMenuGroups, desktop', () => {
  it('has no Edit, and puts Move to… after Copy link', () => {
    expect(ids(taskMenuGroups(base, 'desktop'))).toEqual([
      ['wont', 'copy', 'move', 'history'],
      ['delete'],
    ]);
  });

  it('opens with the Repeating group for a repeating Task', () => {
    const groups = taskMenuGroups({ ...base, repeating: true, skipTo: 'Mon 21' }, 'desktop');
    expect(ids(groups)).toEqual([
      ['complete-one', 'skip', 'stop'],
      ['wont', 'copy', 'move', 'history'],
      ['delete'],
    ]);
  });

  it('shows Delete with ⌘⌫ and short labels', () => {
    const del = taskMenuGroups(base, 'desktop').at(-1)?.items[0];
    expect(del).toMatchObject({ id: 'delete', label: 'Delete', shortcut: '⌘⌫', danger: true });
    expect(taskMenuGroups(base, 'desktop')[0]?.items.map((i) => i.label)).toContain('Copy link');
  });
});

describe('stepTargets', () => {
  const order = ['a', 'b', 'c'];
  it('finds the Tasks before and after', () => {
    expect(stepTargets(order, 'b')).toEqual({ prev: 'a', next: 'c' });
  });
  it('has none past the ends', () => {
    expect(stepTargets(order, 'a')).toEqual({ prev: null, next: 'b' });
    expect(stepTargets(order, 'c')).toEqual({ prev: 'b', next: null });
  });
  it('has none for a Task outside the list', () => {
    expect(stepTargets(order, 'z')).toEqual({ prev: null, next: null });
  });
});

describe('titleScrolledOut', () => {
  it('is true once the sentinel is gone above the top edge', () => {
    expect(titleScrolledOut({ isIntersecting: false, bottom: 10 }, 20)).toBe(true);
  });
  it('is false while it is visible or still below', () => {
    expect(titleScrolledOut({ isIntersecting: true, bottom: 10 }, 20)).toBe(false);
    expect(titleScrolledOut({ isIntersecting: false, bottom: 400 }, 20)).toBe(false);
  });
});

describe('panelRows', () => {
  const today = '2026-12-21';
  const task = {
    state: 'open' as 'open' | 'done' | 'wont',
    due_date: '2026-12-21' as string | null,
    due_time: '09:00' as string | null,
    priority: 2,
    repeat_freq: null as string | null,
    repeat_every: null as number | null,
    repeat_days: null as number | null,
    repeat_mode: null as string | null,
    parent_id: null as string | null,
  };
  const rows = (t: Partial<typeof task>, list: string | null = null) =>
    panelRows({ ...task, ...t }, today, '24h', list);

  it('joins day and time, with the tone of the day', () => {
    expect(rows({})).toMatchObject({
      date: { text: 'Today · 09:00', tone: 'today', empty: false, repeating: false },
    });
  });
  it('flags a repeating Task', () => {
    expect(
      rows({ repeat_freq: 'week', repeat_every: 1, repeat_mode: 'fixed' }).date.repeating,
    ).toBe(true);
  });
  it('is empty without a date', () => {
    expect(rows({ due_date: null, due_time: null }).date).toMatchObject({
      text: '',
      empty: true,
      tone: 'none',
    });
  });
  it('shows an old date of a closed Task as plain, not overdue', () => {
    expect(rows({ state: 'done', due_date: '2026-12-01' }).date.tone).toBe('far');
    expect(rows({ due_date: '2026-12-01' }).date.tone).toBe('overdue');
  });
  it('names the Priority, P4 muted', () => {
    expect(rows({ priority: 1 }).priority).toEqual({ text: 'P1', level: 1, muted: false });
    expect(rows({ priority: 4 }).priority).toEqual({ text: 'P4', level: 4, muted: true });
  });
  it('locks the List of a Sub-task', () => {
    expect(rows({}).list).toEqual({ name: 'Inbox', locked: false });
    expect(rows({ parent_id: 'p' }, 'Home').list).toEqual({ name: 'Home', locked: true });
  });
});

describe('stepOrder', () => {
  const list = ['a', 'b', 'c'];
  it('steps through the list behind the modal for a Task', () => {
    expect(stepOrder(list, ['x', 'y'], false)).toEqual(list);
  });

  it('steps between siblings inside a Sub-task entered through the modal', () => {
    const order = stepOrder(list, ['x', 'y', 'z'], true, 'modal');
    expect(stepTargets(order, 'y')).toEqual({ prev: 'x', next: 'z' });
    expect(stepTargets(order, 'x')).toEqual({ prev: null, next: 'y' });
  });

  it('has nowhere to step until the siblings have loaded', () => {
    expect(stepTargets(stepOrder(list, null, true, 'modal'), 'a')).toEqual({
      prev: null,
      next: null,
    });
  });
});

describe('stepOrder from a list row', () => {
  const visible = ['parent', 'child1', 'child2', 'next'];

  it('walks Sub-tasks in the list order, down and back up', () => {
    const order = stepOrder(visible, ['child1', 'child2'], false, 'list');
    expect(stepTargets(order, 'parent').next).toBe('child1');
    const inChild = stepOrder(visible, ['child1', 'child2'], true, 'list');
    expect(stepTargets(inChild, 'child1')).toEqual({ prev: 'parent', next: 'child2' });
    expect(stepTargets(inChild, 'child2')).toEqual({ prev: 'child1', next: 'next' });
  });

  it('is the siblings only once the Sub-task was entered through the modal', () => {
    const order = stepOrder(visible, ['child1', 'child2'], true, 'modal');
    expect(stepTargets(order, 'child1')).toEqual({ prev: null, next: 'child2' });
  });
});

describe('deleteShortcutApplies', () => {
  const chord = { key: 'Backspace', metaKey: true, ctrlKey: false, altKey: false, shiftKey: false };
  const field = { closest: (sel: string) => (sel.includes('textarea') ? {} : null) };
  const plain = { closest: () => null };

  it('applies to ⌘⌫ when focus is not in a text field', () => {
    expect(deleteShortcutApplies(chord, plain)).toBe(true);
    expect(deleteShortcutApplies(chord, null)).toBe(true);
  });

  it('leaves ⌘⌫ to a text field or editor', () => {
    expect(deleteShortcutApplies(chord, field)).toBe(false);
  });

  it('needs ⌘ and nothing else', () => {
    expect(deleteShortcutApplies({ ...chord, metaKey: false }, plain)).toBe(false);
    expect(deleteShortcutApplies({ ...chord, shiftKey: true }, plain)).toBe(false);
    expect(deleteShortcutApplies({ ...chord, altKey: true }, plain)).toBe(false);
    expect(deleteShortcutApplies({ ...chord, key: 'Delete' }, plain)).toBe(true);
    expect(deleteShortcutApplies({ ...chord, key: 'a' }, plain)).toBe(false);
  });
});

describe('previewTask', () => {
  const task = {
    title: 'Plan',
    due_date: '2026-12-21',
    due_time: '09:00',
    repeat_freq: 'week',
    repeat_every: 1,
    repeat_days: null,
    repeat_mode: 'fixed',
  } as Task;

  it('shows the date as it is being typed', () => {
    const shown = previewTask(task, { date: '2026-12-22', time: null, repeat: null });
    expect(shown).toMatchObject({
      title: 'Plan',
      due_date: '2026-12-22',
      due_time: null,
      repeat_freq: null,
      repeat_every: null,
      repeat_mode: null,
    });
  });

  it('is the Task itself with no preview', () => {
    expect(previewTask(task, null)).toBe(task);
  });
});
