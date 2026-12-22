/**
 * What was typed in the desktop modal's one box and neither saved nor discarded. It is written as it
 * is typed, so it survives the body going away by itself (the app quitting, the Task deleted on
 * another device), and the box opens with it the next time the Task is shown. It never touches the
 * stored Task: only Save does.
 */

export interface TaskText {
  title: string;
  notes: string;
}

export interface TaskDraft {
  text: TaskText;
  /** What the box opened on, to tell which fields were changed. */
  base: TaskText;
}

type DraftStorage = Pick<Storage, 'getItem' | 'setItem' | 'removeItem'>;

const key = (id: string) => `todo.draft.${id}`;

const isText = (v: unknown): v is TaskText =>
  typeof (v as TaskText | null)?.title === 'string' && typeof (v as TaskText).notes === 'string';

/** Drafts by Task id. A storage that fails only loses the draft, never the editing. */
export function taskDrafts(storage: DraftStorage) {
  const quietly = <T>(work: () => T): T | null => {
    try {
      return work();
    } catch {
      return null;
    }
  };
  return {
    keep: (id: string, draft: TaskDraft): void =>
      void quietly(() => storage.setItem(key(id), JSON.stringify(draft))),
    read: (id: string): TaskDraft | null =>
      quietly(() => {
        const found = JSON.parse(storage.getItem(key(id)) ?? 'null') as TaskDraft | null;
        return found && isText(found.text) && isText(found.base) ? found : null;
      }),
    drop: (id: string): void => void quietly(() => storage.removeItem(key(id))),
  };
}

/** The app's drafts. `localStorage` is reached lazily, so importing this never needs a window. */
export const drafts = taskDrafts({
  getItem: (k) => localStorage.getItem(k),
  setItem: (k, v) => localStorage.setItem(k, v),
  removeItem: (k) => localStorage.removeItem(k),
});
