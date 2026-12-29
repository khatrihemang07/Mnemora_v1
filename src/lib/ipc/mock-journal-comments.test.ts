/**
 * Runs the shared fixture (fixtures/journal-comments-rules.json) against the browser mock's
 * `todo_comments_between`. The Rust TestApp test runs the same file
 * (src-tauri/src/todo_comments_day_tests.rs), so the mock cannot drift from Rust (ADR 0009).
 */
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { Comment, Task } from './bindings';
import rules from './fixtures/journal-comments-rules.json';
import { createTodoMock } from './mock-todo';

const LOCAL = { today: '2026-10-21', now: '14:05', offset_min: 120 };

describe('todo_comments_between (browser mock, shared fixture)', () => {
  beforeEach(() => vi.useFakeTimers());
  afterEach(() => vi.useRealTimers());

  it('gives the same days, order and titles as Rust for every fixture case', () => {
    const mock = createTodoMock();
    const call = (cmd: string, args: Record<string, unknown>) => mock.handle(cmd, args);
    const tasks = new Map<string, string>();
    for (const t of rules.tasks) {
      tasks.set(t.key, (call('todo_task_create', { title: t.title }) as Task).id);
    }
    for (const c of rules.comments) {
      vi.setSystemTime(c.at);
      const made = call('todo_comment_add', { taskId: tasks.get(c.task), body: c.body }) as Comment;
      if (c.delete) call('todo_comment_delete', { id: made.id });
    }
    for (const key of rules.completeTasks) {
      call('todo_task_complete', { id: tasks.get(key), local: LOCAL });
    }
    for (const key of rules.deleteTasks) call('todo_task_delete', { id: tasks.get(key) });

    for (const c of rules.cases) {
      const args = {
        firstDay: c.first_day,
        lastDay: c.last_day,
        timeZone: rules.time_zone,
      };
      if ('error' in c && c.error) {
        expect(() => call('todo_comments_between', args)).toThrow();
        continue;
      }
      const rows = call('todo_comments_between', args) as {
        comment: Comment;
        task_title: string;
      }[];
      expect(
        rows.map((r) => ({ body: r.comment.body, task_title: r.task_title })),
        `${c.first_day}..${c.last_day}`,
      ).toEqual(c.expect);
    }
  });
});
