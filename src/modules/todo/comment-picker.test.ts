import { describe, expect, it } from 'vitest';
import type { AllView, Task } from '../../lib/ipc/bindings';
import type { CommentTaskRef } from '../../lib/router';
import { openTasksOf, pickerRows } from './comment-picker';

const task = (id: string, title: string, over: Partial<Task> = {}): Task =>
  ({ id, title, state: 'open', due_date: null, ...over }) as Task;

const ref = (id: string, title: string, due: string | null = null): CommentTaskRef => ({
  id,
  title,
  due,
});

describe('openTasksOf', () => {
  it('lists the open Tasks of every group, in the view order, and leaves out done and Won’t do ones', () => {
    const view = {
      group_by: 'list',
      groups: [
        { key: 'a', adopt: [], tasks: [task('1', 'First'), task('2', 'Done', { state: 'done' })] },
        { key: 'b', adopt: [], tasks: [task('3', 'Third', { due_date: '2026-12-30' })] },
        { key: 'c', adopt: [], tasks: [task('4', 'Gone', { state: 'wont' })] },
      ],
    } as unknown as AllView;

    expect(openTasksOf(view)).toEqual([ref('1', 'First'), ref('3', 'Third', '2026-12-30')]);
  });
});

describe('pickerRows', () => {
  const today = '2026-12-30';
  const tasks = [
    ref('later', 'Plan the trip', '2027-01-05'),
    ref('none', 'Buy milk'),
    ref('due', 'Call the bank', '2026-12-30'),
    ref('late', 'Send the form', '2026-12-01'),
    ref('mine', 'Milk the goat', '2027-02-01'),
  ];

  it('puts today’s and overdue Tasks first, then the rest in their own order', () => {
    expect(pickerRows(tasks, '', today).map((t) => t.id)).toEqual([
      'due',
      'late',
      'later',
      'none',
      'mine',
    ]);
  });

  it('narrows to the Tasks whose title has every typed word, ignoring case and accents', () => {
    expect(pickerRows(tasks, 'milk', today).map((t) => t.id)).toEqual(['none', 'mine']);
    expect(pickerRows(tasks, 'PLAN', today).map((t) => t.id)).toEqual(['later']);
    expect(pickerRows(tasks, 'call bank', today).map((t) => t.id)).toEqual(['due']);
    expect(pickerRows(tasks, 'call dog', today)).toEqual([]);
  });

  it('matches an accented word typed without its accent', () => {
    const cafe = [ref('c', 'Café run')];
    expect(pickerRows(cafe, 'cafe', today).map((t) => t.id)).toEqual(['c']);
  });

  it('a blank query lists everything', () => {
    expect(pickerRows(tasks, '   ', today)).toHaveLength(tasks.length);
  });
});
