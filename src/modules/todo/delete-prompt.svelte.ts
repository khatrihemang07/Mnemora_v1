import type { Task } from '../../lib/ipc/bindings';

/**
 * The question "Delete “Trip” and 4 sub-tasks?" before deleting a Task that has Sub-tasks (ADR
 * 0029): they go with it. A Task without any is deleted at once, as ever. The Dialog in Todo's
 * page answers it.
 */
class DeletePrompt {
  /** The Task asked about, or none when nothing is asked. */
  task = $state.raw<Task | null>(null);
  /** How many Sub-tasks, at any depth, go with it. */
  subtasks = $state(0);
  #resolve: ((yes: boolean) => void) | null = null;

  /** Asks; resolves true when the person confirms. A second question cancels the first. */
  ask(task: Task, subtasks: number): Promise<boolean> {
    this.#resolve?.(false);
    this.task = task;
    this.subtasks = subtasks;
    return new Promise((resolve) => {
      this.#resolve = resolve;
    });
  }

  answer(yes: boolean): void {
    const resolve = this.#resolve;
    this.#resolve = null;
    this.task = null;
    resolve?.(yes);
  }
}

export const deletePrompt = new DeletePrompt();
