/** `todo_inbox_done` in the mock: the shared cases of fixtures/inbox-done.json (ADR 0009). */
import { describe, expect, it } from 'vitest';
import type { InboxDone, Task, TodoList } from './bindings';
import cases from './fixtures/inbox-done.json';
import { createTodoMock } from './mock-todo';

const now = () => ({
  today: new Date().toISOString().slice(0, 10),
  weekday: 'Monday',
  now: '12:00',
  offset_min: 0,
});

function run(tasks: (string | null)[][], complete: string[], mode: string, limit: number) {
  const mock = createTodoMock((k) => (k === 'todo.done_in_lists' ? mode : undefined));
  const lists = new Map<string, string>();
  const ids = new Map<string, string>();
  for (const [title, list, parent] of tasks) {
    if (list && !lists.has(list)) {
      lists.set(list, (mock.handle('todo_list_create', { name: list }) as TodoList).id);
    }
    const task = mock.handle('todo_task_create', {
      title,
      listId: list ? lists.get(list) : null,
      details: {
        priority: null,
        repeat: null,
        understood: null,
        parent_id: parent ? ids.get(parent) : null,
      },
    }) as Task;
    ids.set(title as string, task.id);
  }
  for (const title of complete)
    mock.handle('todo_task_complete', { id: ids.get(title), local: now() });
  const got = mock.handle('todo_inbox_done', { limit, local: now() }) as InboxDone;
  const titles = (rows: Task[]) => rows.map((t) => t.title);
  return { shown: titles(got.done.shown), folded: titles(got.done.folded), more: got.more };
}

describe('todo_inbox_done', () => {
  for (const c of cases.cases) {
    it(c.name, () => {
      expect(run(c.tasks, c.complete, c.mode, c.limit)).toEqual(c.expect);
    });
  }

  it('keeps what was done today out of the fold', () => {
    expect(run([['a']], ['a'], 'today_shown', 50)).toEqual({
      shown: ['a'],
      folded: [],
      more: false,
    });
  });
});
