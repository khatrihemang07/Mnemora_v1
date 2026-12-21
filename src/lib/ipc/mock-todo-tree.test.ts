import { describe, expect, it } from 'vitest';
import type { Task } from './bindings';
import { nestTasks } from './mock-todo-tree';

const task = (id: string, parent: string | null, list: string | null = null): Task =>
  ({
    id,
    list_id: list,
    parent_id: parent,
    depth: 0,
  }) as Task;

const shape = (tasks: Task[]) => nestTasks(tasks).map((t) => [t.id, t.depth, t.parent_id]);

describe('nestTasks', () => {
  it('puts children after their parent, depth first, in the order given', () => {
    expect(
      shape([task('a', null), task('c', 'a'), task('b', null), task('d', 'a'), task('e', 'c')]),
    ).toEqual([
      ['a', 0, null],
      ['c', 1, 'a'],
      ['e', 2, 'c'],
      ['d', 1, 'a'],
      ['b', 0, null],
    ]);
  });

  it('treats a missing parent as no parent', () => {
    expect(shape([task('a', 'gone'), task('b', 'a')])).toEqual([
      ['a', 0, null],
      ['b', 1, 'a'],
    ]);
  });

  it('a parent in another List is no parent', () => {
    expect(shape([task('a', null, 'l1'), task('b', 'a', 'l2')])).toEqual([
      ['a', 0, null],
      ['b', 0, null],
    ]);
  });

  it('cuts a cycle loose and loses nothing', () => {
    const out = shape([task('a', 'b'), task('b', 'a'), task('s', 's')]);
    expect(out).toHaveLength(3);
    expect(out.map((r) => r[0]).sort()).toEqual(['a', 'b', 's']);
  });
});
