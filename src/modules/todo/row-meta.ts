/** Small pure rules of the Task row and the add row; no DOM. */

/** One part of a row's meta line. */
export type MetaPart =
  | 'date'
  | 'time'
  | 'repeat'
  | 'closed'
  | 'occurrence'
  | 'children'
  | 'steps'
  | 'comments';

const PHONE_ORDER: readonly MetaPart[] = [
  'date',
  'time',
  'repeat',
  'closed',
  'occurrence',
  'children',
  'steps',
  'comments',
];

// Desktop copies the reference: date (its Repeat right after), ⤷n/m Sub-tasks, 💬 count, then our
// own extras.
const DESKTOP_ORDER: readonly MetaPart[] = [
  'date',
  'repeat',
  'closed',
  'occurrence',
  'children',
  'comments',
  'time',
  'steps',
];

/** The order the meta line draws its parts in. The phone's stays as it was. */
export const metaOrder = (phone: boolean): readonly MetaPart[] =>
  phone ? PHONE_ORDER : DESKTOP_ORDER;

/** The words of an add row: desktop says "Add task" where the phone says "New task". */
export const addRowLabel = (label: string, phone: boolean): string =>
  !phone && label === 'New task' ? 'Add task' : label;

/**
 * What a row's "⤷ n/m" count does: `fold` the stored fold (everywhere but desktop date views),
 * `inline` toggle all the Sub-tasks under a parent in Today or Upcoming (view-local, never stored),
 * `open` open a Sub-task that has children of its own, `count` only the figure (the desktop Task
 * modal's rows), or null when there are none.
 */
export type ChildrenAction = 'fold' | 'inline' | 'open' | 'count';

export function childrenAction(
  task: { parent_title: string | null; child_total: number },
  ctx: { dateView: boolean; phone: boolean; inline: boolean; modal?: boolean },
): ChildrenAction | null {
  if (task.child_total === 0) return null;
  if (ctx.modal && !ctx.phone) return 'count';
  if (!ctx.dateView || ctx.phone) return 'fold';
  return task.parent_title !== null || ctx.inline ? 'open' : 'inline';
}

/**
 * A date view's "⤷0/4 ›" chip (desktop): the count, whether it points down (its Sub-tasks are listed
 * under the row) and the tooltip, which is also what a screen reader hears.
 */
export function subtaskChip(
  action: 'inline' | 'open',
  expanded: boolean,
  task: { child_done: number; child_total: number },
): { text: string; open: boolean; tip: string } {
  const open = action === 'inline' && expanded;
  const verb = action === 'open' ? 'Open' : open ? 'Hide' : 'Show';
  return {
    text: `${task.child_done}/${task.child_total}`,
    open,
    tip: `${verb} sub-tasks, ${task.child_done} of ${task.child_total} completed`,
  };
}

/**
 * Where a row's fold chevron sits: in the left gutter before the tick on desktop (the reference's
 * "⌄ ○ title"), in the meta line as "⌄ ⤷ n/m" on the phone and wherever the count does something else.
 */
export const foldInGutter = (action: ChildrenAction | null, phone: boolean): boolean =>
  !phone && action === 'fold';

/**
 * The List a desktop row shows at the right of its meta line: the Task's own, or "Inbox" where the
 * view lists every Task with its List (`listed`: Today, Upcoming). The phone keeps its own place for it.
 */
export function listAtRight<L>(
  list: L | null,
  listed: boolean,
  phone: boolean,
): L | 'inbox' | null {
  if (phone) return null;
  return list ?? (listed ? 'inbox' : null);
}

/** One of the icons a row shows on hover. */
export type HoverAction = 'day' | 'edit' | 'when' | 'comment' | 'more';

const OPEN_ACTIONS: readonly HoverAction[] = ['day', 'edit', 'when', 'comment', 'more'];
const CLOSED_ACTIONS: readonly HoverAction[] = ['comment', 'more'];

/** A finished row can still be commented on, and nothing about its date or words changes. */
export const hoverActions = (state: 'open' | 'done' | 'wont'): readonly HoverAction[] =>
  state === 'open' ? OPEN_ACTIONS : CLOSED_ACTIONS;
