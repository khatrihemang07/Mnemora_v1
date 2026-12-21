import { parseHiddenIds, toggleHidden } from './subtask-block';

const KEY = 'mnemora.todo.hideCompletedSubtasks';

/** Reads the stored list; a webview without storage just forgets the choice. */
function load(): string[] {
  try {
    return parseHiddenIds(localStorage.getItem(KEY));
  } catch {
    return [];
  }
}

/**
 * "Hide completed" in the desktop Task modal, remembered per Task on this device only (never synced:
 * it is how this screen looks, not part of the Task).
 */
class SubtaskPrefs {
  #ids = $state.raw<string[]>(load());

  hidden(taskId: string): boolean {
    return this.#ids.includes(taskId);
  }

  set(taskId: string, hidden: boolean): void {
    this.#ids = toggleHidden(this.#ids, taskId, hidden);
    try {
      localStorage.setItem(KEY, JSON.stringify(this.#ids));
    } catch {
      // Storage is full or off: the choice lasts until the app closes.
    }
  }
}

export const subtaskPrefs = new SubtaskPrefs();
