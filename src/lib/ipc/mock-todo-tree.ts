/**
 * The Sub-task tree for the browser mock (ADR 0029). Mirrors crates/todo/src/tree.rs: a flat set
 * of Tasks read as parents above their children, never trusting links blindly (a parent that is
 * missing, in another List or part of a cycle makes a top-level row).
 */

import type { Task } from './bindings';

/** Where each Task of `tasks` hangs: the index of its parent in `tasks`, or null at top level. */
function parents(tasks: readonly Task[]): (number | null)[] {
  const at = new Map(tasks.map((t, i) => [t.id, i]));
  const link = tasks.map((t) => {
    const parent = t.parent_id === null ? undefined : at.get(t.parent_id);
    return parent !== undefined && tasks[parent]?.list_id === t.list_id ? parent : null;
  });
  return tasks.map((_, start) => {
    // Following parents back to `start` is a cycle: `start` is cut loose.
    const seen = new Set<number>();
    let at: number | null = link[start] ?? null;
    while (at !== null) {
      if (at === start) return null;
      if (seen.has(at)) break;
      seen.add(at);
      at = link[at] ?? null;
    }
    return link[start] ?? null;
  });
}

/**
 * `tasks` in tree order: each top-level Task, then its Sub-tasks, depth first; siblings keep the
 * order they came in. Each row gets its `depth`, and its `parent_id` becomes the parent shown
 * above it (null for a top-level row; its `parent_title` still names a parent that is elsewhere).
 */
export function nestTasks(tasks: readonly Task[]): Task[] {
  const parent = parents(tasks);
  const children: number[][] = tasks.map(() => []);
  const roots: number[] = [];
  parent.forEach((p, i) => {
    if (p === null) roots.push(i);
    else children[p]?.push(i);
  });
  const out: Task[] = [];
  const stack: [number, number][] = roots.reverse().map((i) => [i, 0]);
  for (let top = stack.pop(); top; top = stack.pop()) {
    const [i, depth] = top;
    const task = tasks[i] as Task;
    out.push({
      ...task,
      depth,
      parent_id: parent[i] === null ? null : (tasks[parent[i] as number] as Task).id,
    });
    for (const c of [...(children[i] ?? [])].reverse()) stack.push([c, depth + 1]);
  }
  return out;
}
