/**
 * The Sub-task and Attachment rules the browser mock mirrors, run from the fixtures that
 * src-tauri/src/subtask_fixture_tests.rs runs against the real commands (ADR 0009). Keep the two
 * runners in step.
 */
import { describe, expect, it } from 'vitest';
import type { Attachment, Comment, LocalNow, StagedFile, Task } from './bindings';
import attachmentRules from './fixtures/attachments.json';
import subtaskRules from './fixtures/subtasks.json';
import { attachmentImportBytes } from './import-bytes';
import { createAttachmentsMock } from './mock-attachments';
import { createTodoMock } from './mock-todo';

const LOCAL: LocalNow = { today: '2026-10-21', now: '14:05', offset_min: 0 };

/** 'ok', or the error's code (and `:details`, when it has some). */
const outcome = (e: unknown): string => {
  const err = e as { code?: string; details?: string | null };
  return `${err.code ?? 'error'}${err.details ? `:${err.details}` : ''}`;
};

interface SubtaskStep {
  op: 'create' | 'complete' | 'wont_do' | 'reopen' | 'delete' | 'restore' | 'reparent';
  title?: string;
  parent?: string | null;
  task?: string;
}
interface SubtaskCase {
  name: string;
  steps: SubtaskStep[];
  expect: {
    results?: string[];
    states: Record<string, string>;
    counts?: Record<string, [number, number]>;
  };
}

function runSubtasks(c: SubtaskCase) {
  const mock = createTodoMock();
  const ids = new Map<string, string>();
  const id = (title: string | null | undefined) => (title == null ? null : (ids.get(title) ?? '?'));
  const results = c.steps.map((s) => {
    try {
      switch (s.op) {
        case 'create': {
          const details = s.parent ? { parent_id: id(s.parent) } : null;
          const made = mock.handle('todo_task_create', {
            title: s.title,
            listId: null,
            details,
          }) as Task;
          ids.set(s.title as string, made.id);
          break;
        }
        case 'reparent':
          mock.handle('todo_task_reparent', {
            id: id(s.task),
            parentId: id(s.parent),
            before: null,
            after: null,
          });
          break;
        case 'complete':
        case 'wont_do':
          mock.handle(`todo_task_${s.op}`, { id: id(s.task), local: LOCAL });
          break;
        default:
          mock.handle(`todo_task_${s.op}`, { id: id(s.task) });
      }
      return 'ok';
    } catch (e) {
      return outcome(e);
    }
  });
  const read = (title: string): Task | null => {
    try {
      return mock.handle('todo_task', { id: id(title) }) as Task;
    } catch {
      return null;
    }
  };
  const states = Object.fromEntries([...ids.keys()].map((t) => [t, read(t)?.state ?? 'gone']));
  const counts = Object.fromEntries(
    Object.keys(c.expect.counts ?? {}).map((t) => {
      const task = read(t);
      return [t, [task?.child_done, task?.child_total]];
    }),
  );
  return { results, states, counts };
}

describe('Sub-task rules (shared fixture)', () => {
  for (const c of subtaskRules.cases as unknown as SubtaskCase[]) {
    it(c.name, () => {
      const got = runSubtasks(c);
      expect(got.results).toEqual(c.expect.results ?? c.steps.map(() => 'ok'));
      expect(got.states).toEqual(c.expect.states);
      if (c.expect.counts) expect(got.counts).toEqual(c.expect.counts);
    });
  }
});

interface AttachmentStep {
  op: 'import' | 'comment' | 'remove_file' | 'notes_add' | 'notes_remove';
  name?: string;
  size?: number;
  fill?: number;
  body?: string;
  files?: string[];
  comment?: number;
  file?: number;
}
interface AttachmentCase {
  name: string;
  steps: AttachmentStep[];
  expect: { results: string[]; comment_files?: string[]; notes_files?: string[] };
}

async function runAttachments(c: AttachmentCase) {
  const todo = createTodoMock();
  const mock = createAttachmentsMock({ todo, journal: { handle: () => ({}), bodyOf: () => '' } });
  const task = todo.handle('todo_task_create', { title: 'Task', listId: null }) as Task;
  const staged = new Map<string, StagedFile>();
  const comments: string[] = [];
  const list = (kind: string, owner: string) =>
    mock.handle('attachment_list', { ownerKind: kind, ownerIds: [owner] }) as Attachment[];
  const results: string[] = [];
  for (const s of c.steps) {
    try {
      switch (s.op) {
        case 'import': {
          const bytes = new Uint8Array(s.size ?? 0).fill(s.fill ?? 0);
          const done = await attachmentImportBytes(s.name as string, null, bytes);
          if (done.status === 'error') throw done.error;
          staged.set(s.name as string, done.data);
          break;
        }
        case 'comment': {
          const made = mock.handle('todo_comment_add_with_files', {
            taskId: task.id,
            body: s.body,
            files: (s.files ?? []).map((n) => staged.get(n)),
          }) as Comment;
          comments.push(made.id);
          break;
        }
        case 'remove_file':
          mock.handle('attachment_remove', {
            id: list('comment', comments[s.comment ?? 0] ?? '')[s.file ?? 0]?.id,
          });
          break;
        case 'notes_add':
          mock.handle('todo_task_change_notes_files', {
            taskId: task.id,
            add: (s.files ?? []).map((n) => staged.get(n)),
            remove: [],
          });
          break;
        case 'notes_remove':
          mock.handle('todo_task_change_notes_files', {
            taskId: task.id,
            add: [],
            remove: [list('task_notes', task.id)[s.file ?? 0]?.id],
          });
          break;
      }
      results.push('ok');
    } catch (e) {
      results.push(outcome(e));
    }
  }
  const names = (kind: string, owner: string | undefined) =>
    owner === undefined ? [] : list(kind, owner).map((a) => a.name);
  return {
    results,
    comment_files: names('comment', comments[0]),
    notes_files: names('task_notes', task.id),
  };
}

describe('Attachment rules (shared fixture)', () => {
  for (const c of attachmentRules.cases as unknown as AttachmentCase[]) {
    it(c.name, async () => {
      const got = await runAttachments(c);
      expect(got.results).toEqual(c.expect.results);
      if (c.expect.comment_files) expect(got.comment_files).toEqual(c.expect.comment_files);
      if (c.expect.notes_files) expect(got.notes_files).toEqual(c.expect.notes_files);
    });
  }
});
