// The desktop Task modal's pure parts, and the ⋯ menu's item list that the phone's TaskMenuSheet shares.
import type { Task } from '../../lib/ipc/bindings';
import type { TimeFormat } from '../../lib/time/format';
import type { RepeatRule } from '../../lib/ui/when-repeat';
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

/**
 * What the ↑ ↓ buttons and ⌘↑ ⌘↓ walk. Opened from a list row (`via` 'list'), the list's visible
 * order, Sub-tasks included, in both directions, so a step down into a Sub-task can be undone with
 * a step up. A Sub-task entered through the modal (`via` 'modal': its row, the parent pill) walks
 * its siblings (the parent's Sub-tasks, in order); siblings not loaded yet leave nowhere to step.
 */
export const stepOrder = (
  listOrder: string[],
  siblings: string[] | null,
  subtask: boolean,
  via: 'list' | 'modal' = 'list',
): string[] => (subtask && via === 'modal' ? (siblings ?? []) : listOrder);

/** The parts of a key event the delete chord reads. */
export interface DeleteKeyEvent {
  key: string;
  metaKey: boolean;
  ctrlKey: boolean;
  altKey: boolean;
  shiftKey: boolean;
}

/** Elements ⌘⌫ belongs to (delete a word or line): fields, the Markdown editor and the Capture box. */
const TEXT_AREAS =
  'input, textarea, select, [contenteditable]:not([contenteditable="false"]), [role="textbox"], .cm-editor, [data-capture-box]';

/** ⌘⌫ (or ⌘Delete) deletes the Task, except where focus is in a text field or editor, which keep their own. */
export function deleteShortcutApplies(
  e: DeleteKeyEvent,
  target: { closest: (selector: string) => unknown } | null,
): boolean {
  if (!e.metaKey || e.ctrlKey || e.altKey || e.shiftKey) return false;
  if (e.key !== 'Backspace' && e.key !== 'Delete') return false;
  return !(typeof target?.closest === 'function' && target.closest(TEXT_AREAS) !== null);
}

/** The title's marker has scrolled off the top of its scroller: the header shows the title instead of the List. */
export const titleScrolledOut = (
  entry: { isIntersecting: boolean; bottom: number },
  rootTop: number,
): boolean => !entry.isIntersecting && entry.bottom <= rootTop + 1;

/** The type of the modal's title, read or edited. */
export const MODAL_TITLE_LOOK =
  'min-w-0 flex-1 pt-0.5 font-content text-xl leading-[1.35] font-(weight:--display-weight)';

/** The When being typed in the title, before it is saved. */
export interface WhenPreview {
  date: string | null;
  time: string | null;
  repeat: RepeatRule | null;
}

/** The Task as the side panel shows it while a title is typed: its When is the one being read. */
export const previewTask = (task: Task, when: WhenPreview | null): Task =>
  when === null
    ? task
    : {
        ...task,
        due_date: when.date,
        due_time: when.time,
        repeat_freq: when.repeat?.freq ?? null,
        repeat_every: when.repeat?.every ?? null,
        repeat_days: when.repeat?.days ?? null,
        repeat_mode: when.repeat?.mode ?? null,
      };

/** The side panel's fields. */
export type PanelField = 'list' | 'date' | 'priority';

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
