// The desktop Task modal's pure parts, and the ⋯ menu's item list that the phone's TaskMenuSheet shares.
import type { Task } from '../../lib/ipc/bindings';
import type { TimeFormat } from '../../lib/time/format';
import { formatHm } from '../../lib/ui/when-time';
import { taskRepeat, type WhenTone, whenLook } from './dates';

export type MenuActionId =
  | 'edit'
  | 'move'
  | 'complete-one'
  | 'skip'
  | 'stop'
  | 'wont'
  | 'copy'
  | 'history'
  | 'delete';

export interface MenuAction {
  id: MenuActionId;
  label: string;
  /** A hint such as `⌘⌫` (desktop only). */
  shortcut?: string;
  danger?: boolean;
}

/** Items kept together between hairlines; `heading` names the group ("Repeating task"). */
export interface MenuGroup {
  heading?: string;
  items: MenuAction[];
}

export interface MenuInput {
  /** Only an open Task can be won't-do'd, completed or skipped. */
  isOpen: boolean;
  repeating: boolean;
  /** The next date as text ("Fri 18 Dec"), or null when the Task does not repeat. */
  skipTo: string | null;
  /** A Sub-task follows its parent's List, so it has no Move to…. */
  subtask: boolean;
}

/**
 * The Task ⋯ menu's items, one list for both platforms. The phone keeps its order and long labels
 * (Edit task first; Move to… with it); the desktop has no Edit (the title edits in place) and its
 * order is the repeating group, Won't do, Copy link, Move to…, View history, then Delete (⌘⌫).
 */
export function taskMenuGroups(input: MenuInput, platform: 'phone' | 'desktop'): MenuGroup[] {
  const { isOpen, repeating, skipTo, subtask } = input;
  const phone = platform === 'phone';
  const move: MenuAction[] = subtask ? [] : [{ id: 'move', label: 'Move to…' }];
  const repeatGroup: MenuGroup[] =
    repeating && isOpen
      ? [
          {
            heading: 'Repeating task',
            items: [
              { id: 'complete-one', label: 'Complete this one' },
              ...(skipTo
                ? [
                    {
                      id: 'skip' as const,
                      label: `Skip to ${skipTo}`,
                      shortcut: phone ? undefined : '⇧Space',
                    },
                  ]
                : []),
              { id: 'stop', label: 'Stop repeating' },
            ],
          },
        ]
      : [];
  const wont: MenuAction[] = isOpen
    ? [
        {
          id: 'wont',
          label: 'Won’t do',
          shortcut: phone || repeatGroup.length > 0 ? undefined : '⇧Space',
        },
      ]
    : [];
  const copy: MenuAction = { id: 'copy', label: phone ? 'Copy link to task' : 'Copy link' };
  const history: MenuAction = { id: 'history', label: 'View history' };
  const del: MenuAction = {
    id: 'delete',
    label: phone ? 'Delete task' : 'Delete',
    shortcut: phone ? undefined : '⌘⌫',
    danger: true,
  };
  const groups: MenuGroup[] = phone
    ? [
        { items: [{ id: 'edit', label: 'Edit task' }, ...move] },
        ...repeatGroup,
        { items: [...wont, copy, history] },
        { items: [del] },
      ]
    : [...repeatGroup, { items: [...wont, copy, ...move, history] }, { items: [del] }];
  return groups;
}

/** The Tasks before and after the open one in the list behind the modal (null at an end or when it is not there). */
export function stepTargets(
  order: string[],
  id: string,
): { prev: string | null; next: string | null } {
  const at = order.indexOf(id);
  if (at === -1) return { prev: null, next: null };
  return { prev: order[at - 1] ?? null, next: order[at + 1] ?? null };
}

/** The title's marker has scrolled off the top of its scroller: the header shows the title instead of the List. */
export const titleScrolledOut = (
  entry: { isIntersecting: boolean; bottom: number },
  rootTop: number,
): boolean => !entry.isIntersecting && entry.bottom <= rootTop + 1;

export interface PanelRows {
  list: { name: string; locked: boolean };
  date: { text: string; tone: WhenTone; empty: boolean; repeating: boolean };
  priority: { text: string; level: number; muted: boolean };
}

/** What the side panel's three rows show for a Task. */
export function panelRows(
  task: Pick<
    Task,
    | 'state'
    | 'due_date'
    | 'due_time'
    | 'priority'
    | 'repeat_freq'
    | 'repeat_every'
    | 'repeat_days'
    | 'repeat_mode'
    | 'parent_id'
  >,
  today: string,
  format: TimeFormat,
  listName: string | null,
): PanelRows {
  const look = whenLook(task.due_date, today);
  // Only an open Task is Overdue; a closed one's old date is just a date.
  const tone = task.state !== 'open' && look.tone === 'overdue' ? 'far' : look.tone;
  const empty = task.due_date === null;
  const text = empty
    ? ''
    : [look.label, task.due_time === null ? null : formatHm(task.due_time, format)]
        .filter((p) => p !== null)
        .join(' · ');
  return {
    list: { name: listName ?? 'Inbox', locked: task.parent_id !== null },
    date: { text, tone, empty, repeating: taskRepeat(task as Task) !== null },
    priority: { text: `P${task.priority}`, level: task.priority, muted: task.priority >= 4 },
  };
}
