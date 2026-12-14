import { toast } from 'svelte-sonner';

type SwipeDirection = 'top' | 'right' | 'bottom' | 'left';

/** Lifetimes in ms: a toast with a button, and every error, stays for Important. */
export const IMPORTANT_MS = 5000;
/** A plain confirmation or notice, and a copy or open-folder failure, stays for Minor. */
export const MINOR_MS = 2000;

/** Every toast uses this id: one toast on screen, and a new one replaces it. */
const SLOT = 'mnemora-toast';

/** The Undo actions of one kind that the toast on show now stands for. */
interface Group {
  key: string;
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
}

/** Shows the one toast. A toast that ends of itself (or is closed) ends the group it showed. */
function show(
  send: (message: string, data: Record<string, unknown>) => unknown,
  message: string,
  options: Record<string, unknown>,
  group: Group | null = null,
) {
  const end = () => {
    if (current === group) current = null;
  };
  send(message, { ...options, id: SLOT, onAutoClose: end, onDismiss: end });
}

/** Plain confirmation. */
export const notify = (message: string, duration = MINOR_MS) => {
  current = null;
  show(toast, message, { duration });
};

/** A failure: Important, unless a Minor `duration` is passed (copy and open-folder failures). */
export const notifyError = (message: string, duration = IMPORTANT_MS) => {
  current = null;
  show(toast.error, message, { duration });
};

/** A confirmation with one follow-up action, e.g. "Moved to Mon 19 Oct · Show". */
export const notifyAction = (message: string, label: string, onClick: () => void) => {
  current = null;
  show(toast, message, { duration: IMPORTANT_MS, action: { label, onClick } });
};

/**
 * N10-A: destructive actions complete at once and offer Undo for the toast's lifetime. With
 * `opts.group`, actions of the same kind within that lifetime merge into one toast ("3 Tasks
 * completed"), each restarting the 5s, and Undo reverts them all, newest first. Anything else
 * (another kind, an error, a confirmation) replaces the toast and drops the group's Undo.
 */
export const notifyUndo = (message: string, onUndo: () => void, opts: UndoOptions = {}) => {
  const count = opts.count ?? 1;
  let group: Group | null = null;
  if (opts.group !== undefined && current?.key === opts.group) {
    group = current;
    group.undos.push(onUndo);
    group.count += count;
    group.wheres.push(opts.where);
  } else if (opts.group !== undefined) {
    group = { key: opts.group, undos: [onUndo], count, wheres: [opts.where] };
  }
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
  show(toast, text, { duration: IMPORTANT_MS, action: { label: 'Undo', onClick: run } }, group);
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
