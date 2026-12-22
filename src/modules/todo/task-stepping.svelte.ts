import { createQuery } from '@tanstack/svelte-query';
import { viewport } from '../../lib/viewport.svelte';
import { childrenQuery } from './queries';
import { drawnSubtasks, visibleSubtasks } from './subtask-block';
import { subtaskPrefs } from './subtask-prefs.svelte';
import { taskFocus } from './task-focus.svelte';
import { stepOrder, stepTargets } from './task-modal';
import { taskSheet } from './task-sheet.svelte';

/** What the stepper reads from the open Task; all of it can change while the sheet stays open. */
export interface StepperSource {
  id: () => string;
  /** The parent's id while the open Task has one. */
  parentId: () => string | null;
  /** The open Task is shown as a Sub-task (it has a parent to name). */
  subtask: () => boolean;
}

/**
 * Which Task ⌘↑ ⌘↓ and the modal's ↑ ↓ buttons lead to. Opened from a list row they walk the list's
 * visible order (taken when the sheet opens, again if the Task is not in it); a Sub-task entered
 * through the modal walks its siblings, minus completed ones while they are hidden. Create it while
 * a component initialises (it runs a query), and call `start()` from `onMount`.
 */
export class TaskStepper {
  readonly #src: StepperSource;
  /** The Tasks in the list behind the sheet, as they were when it opened. */
  #order = $state.raw<string[]>([]);
  /** The parent's Sub-tasks: the siblings, and the count on the parent pill. */
  readonly siblingsQuery;
  get siblings(): string[] | null {
    const rows = this.siblingsQuery.data;
    const parent = this.#src.parentId();
    if (!rows || !parent) return null;
    const hidden = subtaskPrefs.hidden(parent);
    // Mac and web draw the done ones under the add row, so ↑ ↓ reach them last; the phone keeps its order.
    if (viewport.isPhone) return visibleSubtasks(rows, hidden, this.#src.id()).map((t) => t.id);
    const drawn = drawnSubtasks(rows, hidden, this.#src.id());
    return [...drawn.open, ...drawn.closed].map((t) => t.id);
  }

  /** The Tasks before and after the open one (null past the ends). */
  get steps(): { prev: string | null; next: string | null } {
    return stepTargets(
      stepOrder(this.#order, this.siblings, this.#src.subtask(), taskSheet.via),
      this.#src.id(),
    );
  }

  constructor(src: StepperSource) {
    this.#src = src;
    this.siblingsQuery = createQuery(() => ({
      ...childrenQuery(src.parentId() ?? ''),
      enabled: !!src.parentId(),
    }));
  }

  /** Remembers the list's order as it is now. */
  start(): void {
    this.#order = taskFocus.ids();
  }

  /** Shows the previous (-1) or next (1) Task. */
  step(delta: number): void {
    const id = this.#src.id();
    const subtask = this.#src.subtask();
    if (!this.#order.includes(id) && !(subtask && taskSheet.via === 'modal')) this.start();
    const next = stepTargets(stepOrder(this.#order, this.siblings, subtask, taskSheet.via), id)[
      delta < 0 ? 'prev' : 'next'
    ];
    if (next) taskSheet.switchTo(next);
  }
}
