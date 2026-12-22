import { toast } from 'svelte-sonner';
import ToastText from './ToastText.svelte';

type SwipeDirection = 'top' | 'right' | 'bottom' | 'left';

/** Lifetimes in ms: a toast with a button, and every error, stays for Important. */
export const IMPORTANT_MS = 5000;
/** A plain confirmation or notice, and a copy or open-folder failure, stays for Minor. */
export const MINOR_MS = 2000;

/**
 * A toast's words: plain text, or parts where a `link` is underlined (a List name that opens the
 * List, or a date that is only underlined), a `cut` is a name that gives way with an ellipsis where
 * the line is too short, and the rest is plain.
 */
export type ToastPart = string | { link: string; onClick?: () => void } | { cut: string };
export type ToastMessage = string | ToastPart[];

/** `Deleted “‹name›” and 3 sub-tasks`: words, the first quoted name, and words after it. */
const NAME_THEN_MORE = /^([^“]*“)(.+?)(”.+)$/s;

/** So that what follows a name is never what a long name cuts off. */
function keepRest(message: ToastMessage): ToastMessage {
  if (typeof message !== 'string') return message;
  const found = NAME_THEN_MORE.exec(message);
  if (!found) return message;
  const [, before = '', name = '', after = ''] = found;
  return [before, { cut: name }, after];
}

/** Every toast has an id of its own: a new one dismisses the one on show, which slides up and fades. */
let serial = 0;
/** The toast on show now (null once it has ended or was never shown). */
let onShow: string | null = null;

/** The Undo actions of one kind that the toast on show now stands for. */
interface Group {
  key: string;
  /** The toast that shows this group, so a merge updates it in place. */
  id: string;
  /** The things (Task ids) the group counts, so a second change to one of them is not a second thing. */
  subjects: Set<string>;
  /** Oldest first; Undo runs them newest first. */
  undos: (() => void)[];
  count: number;
  /** Where each action put its things (a day, a List), if it said. */
  wheres: (string | undefined)[];
}
let current: Group | null = null;

export interface UndoOptions {
  /** Actions with the same `group` that land while the toast is up merge into it. */
  group?: string;
  /** The merged message for `n` things, and where they all went (null when to different places). */
  many?: (n: number, where: string | null) => string;
  /** How many things this action covers (default 1; Reschedule covers several). */
  count?: number;
  /** Where this action put them, for the merged message. */
  where?: string;
  /** What this action is about (a Task id). Another action on the same subject does not add to the count. */
  subject?: string;
}

/**
 * Shows the one toast. A toast already on show is dismissed (it slides up and fades) unless this
 * one merges into it (`id` given: same toast, updated in place). A toast that ends of itself (or is
 * closed) ends the group it showed.
 */
function show(
  send: (message: string | typeof ToastText, data: Record<string, unknown>) => unknown,
  message: ToastMessage,
  options: Record<string, unknown>,
  group: Group | null = null,
  id?: string,
) {
  const mine = id ?? `mnemora-toast-${++serial}`;
  if (id === undefined && onShow !== null) toast.dismiss(onShow);
  onShow = mine;
  const end = () => {
    if (current === group) current = null;
    if (onShow === mine) onShow = null;
  };
  const words = keepRest(message);
  const rich = typeof words !== 'string';
  send(rich ? ToastText : words, {
    ...options,
    ...(rich ? { componentProps: { parts: words } } : {}),
    id: mine,
    onAutoClose: end,
    onDismiss: end,
  });
}

/** Plain confirmation. */
export const notify = (message: ToastMessage, duration = MINOR_MS) => {
  current = null;
  show(toast, message, { duration });
};

/** A failure: Important, unless a Minor `duration` is passed (copy and open-folder failures). */
export const notifyError = (message: ToastMessage, duration = IMPORTANT_MS) => {
  current = null;
  show(toast.error, message, { duration });
};

/** A confirmation with one follow-up action, e.g. "Moved to Mon 19 Oct · Show". */
export const notifyAction = (message: ToastMessage, label: string, onClick: () => void) => {
  current = null;
  show(toast, message, { duration: IMPORTANT_MS, action: { label, onClick } });
};

/**
 * N10-A: destructive actions complete at once and offer Undo for the toast's lifetime. With
 * `opts.group`, actions of the same kind within that lifetime merge into one toast ("3 Tasks
 * completed"), each restarting the 5s, and Undo reverts them all, newest first. Anything else
 * (another kind, an error, a confirmation) replaces the toast and drops the group's Undo.
 */
export const notifyUndo = (message: ToastMessage, onUndo: () => void, opts: UndoOptions = {}) => {
  const count = opts.count ?? 1;
  let group: Group | null = null;
  if (opts.group !== undefined && current?.key === opts.group) {
    group = current;
    group.undos.push(onUndo);
    if (opts.subject === undefined || !group.subjects.has(opts.subject)) group.count += count;
    group.wheres.push(opts.where);
  } else if (opts.group !== undefined) {
    group = {
      key: opts.group,
      id: '',
      subjects: new Set(),
      undos: [onUndo],
      count,
      wheres: [opts.where],
    };
  }
  if (group && opts.subject !== undefined) group.subjects.add(opts.subject);
  // A merge updates the toast that shows the group; it only holds while that toast is still up.
  const merged = group !== null && group === current && group.id !== '' && onShow === group.id;
  current = group;
  let text = message;
  if (group && group.count > 1 && opts.many) {
    const first = group.wheres[0];
    const same = first !== undefined && group.wheres.every((w) => w === first);
    text = opts.many(group.count, same ? first : null);
  }
  const undos = group?.undos ?? [onUndo];
  const run = () => {
    if (current === group) current = null;
    // Once only: take the list, so a second click finds nothing.
    for (const undo of undos.splice(0).reverse()) undo();
  };
  show(
    toast,
    text,
    { duration: IMPORTANT_MS, action: { label: 'Undo', onClick: run } },
    group,
    merged ? group?.id : undefined,
  );
  if (group) group.id = onShow ?? '';
};

/**
 * The ways a phone's toast can be swiped away: sideways, or towards the edge it sits at (down at
 * the bottom, up at the top while a sheet is open). The desktop keeps sonner's own mouse drag.
 */
export const toastSwipeDirections = (
  isPhone: boolean,
  atTop: boolean,
): SwipeDirection[] | undefined =>
  isPhone ? ['left', 'right', atTop ? 'top' : 'bottom'] : undefined;
