/** The rules of the Journal's "Comment on a task" picker: which open Tasks it offers, in what order. */
import type { AllView } from '../../lib/ipc/bindings';
import type { CommentTaskRef } from '../../lib/router';
import { foldWord } from '../../lib/ui/mark-words';

/** The open Tasks of an All view, in the view's order (done and Won't do ones are left out). */
export function openTasksOf(view: AllView): CommentTaskRef[] {
  return view.groups.flatMap((g) =>
    g.tasks
      .filter((t) => t.state === 'open')
      .map((t) => ({ id: t.id, title: t.title, due: t.due_date })),
  );
}

/**
 * The picker's rows for the typed text: a Task matches when every typed word is inside its title
 * (case and accents ignored). Today's and overdue Tasks come first; the rest keep their order.
 */
export function pickerRows(
  tasks: CommentTaskRef[],
  query: string,
  today: string,
): CommentTaskRef[] {
  const words = query.trim().split(/\s+/).filter(Boolean).map(foldWord);
  const matches = (t: CommentTaskRef) => {
    const title = foldWord(t.title);
    return words.every((w) => title.includes(w));
  };
  const due = (t: CommentTaskRef) => (t.due !== null && t.due <= today ? 0 : 1);
  return tasks
    .map((t, i) => ({ t, i }))
    .filter(({ t }) => matches(t))
    .sort((a, b) => due(a.t) - due(b.t) || a.i - b.i)
    .map(({ t }) => t);
}
