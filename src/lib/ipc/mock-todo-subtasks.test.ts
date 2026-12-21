/** The browser mock's Sub-task behaviour (ADR 0029), mirroring crates/todo/src/subtask_tests.rs. */
import { describe, expect, it } from 'vitest';
import type {
  AllView,
  Completion,
  InboxView,
  ListView,
  LocalNow,
  Task,
  TodayView,
  TreeCounts,
} from './bindings';
import { createTodoMock } from './mock-todo';

const local: LocalNow = { today: '2099-10-20', now: '09:00', offset_min: 0 };

function setup() {
  const m = createTodoMock();
  const h = <T>(cmd: string, a: Record<string, unknown> = {}) => m.handle(cmd, a) as T;
  const top = (title: string, listId: string | null = null) =>
    h<Task>('todo_task_create', { title, listId });
  const sub = (title: string, parent: string) =>
    h<Task>('todo_task_create', { title, listId: null, details: { parent_id: parent } });
  const inbox = () =>
    h<InboxView>('todo_inbox', { local }).groups.flatMap((g) =>
      g.tasks.map((t) => [t.title, t.depth]),
    );
  const state = (id: string) => h<Task>('todo_task', { id }).state;
  return { m, h, top, sub, inbox, state };
}

describe('Sub-tasks in the mock', () => {
  it('a Sub-task takes its parent’s List and lists under it, with counts', () => {
    const { h, top, sub } = setup();
    const list = h<{ id: string }>('todo_list_create', { name: 'Home' });
    const p = top('Parent', list.id);
    const a = sub('A', p.id);
    sub('Deep', a.id);
    expect(a.list_id).toBe(list.id);
    const view = h<ListView>('todo_list', { id: list.id, local });
    expect(
      view.groups[0]?.tasks.map((t) => [t.title, t.depth, t.child_total, t.child_done]),
    ).toEqual([
      ['Parent', 0, 1, 0],
      ['A', 1, 1, 0],
      ['Deep', 2, 0, 0],
    ]);
  });

  it('refuses a missing parent and a List change of a Sub-task', () => {
    const { h, top, sub } = setup();
    expect(() => sub('A', 'nope')).toThrow();
    const list = h<{ id: string }>('todo_list_create', { name: 'Home' });
    const a = sub('A', top('P').id);
    expect(() => h('todo_task_move', { id: a.id, listId: list.id })).toThrow();
  });

  it('ticking a parent closes its open descendants and counts them; Undo reopens only those', () => {
    const { h, top, sub, state } = setup();
    const p = top('P');
    const a = sub('A', p.id);
    const b = sub('B', a.id);
    const early = sub('Early', p.id);
    h('todo_task_complete', { id: early.id, local });
    const done = h<Completion>('todo_task_complete', { id: p.id, local });
    expect(done.cascaded).toBe(2);
    expect([p.id, a.id, b.id].map(state)).toEqual(['done', 'done', 'done']);
    h('todo_task_reopen_cascade', { id: p.id });
    expect([p.id, a.id, b.id, early.id].map(state)).toEqual(['open', 'open', 'open', 'done']);
  });

  it('reopening the parent alone leaves its Sub-tasks closed; reopening a Sub-task reopens its parents', () => {
    const { h, top, sub, state } = setup();
    const p = top('P');
    const a = sub('A', p.id);
    h('todo_task_complete', { id: p.id, local });
    h('todo_task_reopen', { id: p.id });
    expect(state(a.id)).toBe('done');
    h('todo_task_complete', { id: p.id, local });
    h('todo_task_reopen', { id: a.id });
    expect([p.id, a.id].map(state)).toEqual(['open', 'open']);
  });

  it('Won’t do cascades too', () => {
    const { h, top, sub, state } = setup();
    const p = top('P');
    const a = sub('A', p.id);
    h('todo_task_wont_do', { id: p.id, local });
    expect(state(a.id)).toBe('wont');
  });

  it('done Sub-tasks stay in the tree under an open parent', () => {
    const { h, top, sub, inbox } = setup();
    const p = top('P');
    const a = sub('A', p.id);
    sub('B', p.id);
    h('todo_task_complete', { id: a.id, local });
    expect(inbox()).toEqual([
      ['P', 0],
      ['A', 1],
      ['B', 1],
    ]);
  });

  it('counts, children and collapse', () => {
    const { h, top, sub } = setup();
    const p = top('P');
    const a = sub('A', p.id);
    sub('B', a.id);
    h('todo_task_complete', { id: a.id, local });
    expect(h<TreeCounts>('todo_task_tree_counts', { id: p.id })).toEqual({
      descendants: 2,
      open: 0,
    });
    expect(h<Task[]>('todo_task_children', { id: p.id }).map((t) => t.title)).toEqual(['A']);
    expect(h<Task>('todo_task_set_collapsed', { id: p.id, collapsed: true }).collapsed).toBe(true);
  });

  it('deleting a parent deletes the tree and restore brings all of it back', () => {
    const { h, top, sub, inbox } = setup();
    const p = top('P');
    const a = sub('A', p.id);
    sub('B', a.id);
    const gone = sub('Gone before', p.id);
    h('todo_task_delete', { id: gone.id });
    h('todo_task_delete', { id: p.id });
    expect(inbox()).toEqual([]);
    h('todo_task_restore', { id: p.id });
    expect(inbox()).toEqual([
      ['P', 0],
      ['A', 1],
      ['B', 2],
    ]);
  });

  it('reparent moves a Task and its tree, and refuses a cycle', () => {
    const { h, top, sub, inbox } = setup();
    const p = top('P');
    const q = top('Q');
    const a = sub('A', p.id);
    sub('B', a.id);
    h('todo_task_reparent', { id: a.id, parentId: q.id, before: null, after: null });
    expect(inbox()).toEqual([
      ['P', 0],
      ['Q', 0],
      ['A', 1],
      ['B', 2],
    ]);
    expect(() =>
      h('todo_task_reparent', { id: q.id, parentId: a.id, before: null, after: null }),
    ).toThrow();
    h('todo_task_reparent', { id: a.id, parentId: null, before: q.id, after: null });
    expect(inbox().map((r) => r[1])).toEqual([0, 0, 0, 1]);
  });

  it('reparent into a List parent takes the whole tree into it', () => {
    const { h, top, sub } = setup();
    const list = h<{ id: string }>('todo_list_create', { name: 'Home' });
    const p = top('P', list.id);
    const x = top('X');
    const y = sub('Y', x.id);
    h('todo_task_reparent', { id: x.id, parentId: p.id, before: null, after: null });
    expect(h<Task>('todo_task', { id: y.id }).list_id).toBe(list.id);
  });

  it('a dated Sub-task is a flat row in Today that names its parent', () => {
    const { h, top, sub } = setup();
    const p = top('Trip');
    const a = sub('Book', p.id);
    h('todo_task_set_when', { id: a.id, date: local.today, time: null, repeat: null, local });
    const today = h<TodayView>('todo_today', { local });
    const rows = today.groups.flatMap((g) => g.tasks);
    expect(rows.map((t) => [t.title, t.depth, t.parent_title])).toEqual([['Book', 0, 'Trip']]);
  });

  it('a repeating parent’s Sub-tasks come back open, and Undo of a Skip puts them back', () => {
    const { h, top, sub, state } = setup();
    const p = top('Daily');
    h('todo_task_set_when', {
      id: p.id,
      date: local.today,
      time: null,
      repeat: { freq: 'day', every: 1, days: null, mode: 'fixed' },
      local,
    });
    const a = sub('A', p.id);
    h('todo_task_complete', { id: a.id, local });
    const done = h<Completion>('todo_task_complete', { id: p.id, local });
    expect(done.occurrence).not.toBeNull();
    expect(state(a.id)).toBe('open');
    // The done copy keeps who was ticked.
    expect(h<Task[]>('todo_task_children', { id: (done.occurrence as Task).id })).toHaveLength(1);
    // Skip, then Undo.
    h('todo_task_complete', { id: a.id, local });
    const before = h<Task>('todo_task', { id: p.id });
    h('todo_task_skip', { id: p.id, local });
    expect(state(a.id)).toBe('open');
    h('todo_tasks_restore_when', {
      changes: [
        {
          id: p.id,
          due_date: before.due_date,
          due_time: null,
          repeat: { freq: 'day', every: 1, days: null, mode: 'fixed' },
        },
      ],
    });
    expect(state(a.id)).toBe('done');
  });

  it('All lists Sub-tasks nested too', () => {
    const { h, top, sub } = setup();
    const p = top('P');
    sub('A', p.id);
    const all = h<AllView>('todo_all', { local });
    expect(all.groups.flatMap((g) => g.tasks.map((t) => t.depth))).toEqual([0, 1]);
  });

  it('shows a Sub-task’s adds, moves and cascades in the Task’s History', () => {
    const { h, top, sub } = setup();
    const p = top('Trip');
    const q = top('Chores');
    const a = sub('Hotel', p.id);
    sub('Flights', p.id);
    h('todo_task_reparent', { id: a.id, parentId: q.id, before: null, after: null });
    h('todo_task_reparent', { id: a.id, parentId: null, before: null, after: null });
    h('todo_task_complete', { id: p.id, local });
    const lines = (id: string) =>
      h<{ days: { rows: { kind: string; line: string }[] }[] }>('activity_item', {
        item: { module: 'todo', entity: 'task', id },
        cursor: null,
        limit: 50,
      })
        .days.flatMap((d) => d.rows)
        .map((r) => [r.kind, r.line])
        .reverse();
    expect(lines(a.id)).toEqual([
      ['subtask_added', 'Added sub-task to Trip'],
      ['subtask_moved', 'Moved under Chores'],
      ['subtask_moved', 'Moved out of Chores'],
    ]);
    expect(lines(p.id)).toEqual([
      ['created', 'Created'],
      ['subtask_added', 'Added sub-task Hotel'],
      ['subtask_added', 'Added sub-task Flights'],
      ['done', 'Done with 1 sub-task'],
    ]);
  });

  it('a Sub-task ticked a moment before its parent is not taken back by the parent’s Undo', () => {
    const { h, top, sub, state } = setup();
    const p = top('P');
    const mine = sub('Mine', p.id);
    sub('Open', p.id);
    h('todo_task_complete', { id: mine.id, local });
    h('todo_task_complete', { id: p.id, local });
    h('todo_task_reopen_cascade', { id: p.id });
    expect(state(mine.id)).toBe('done');
  });
});
