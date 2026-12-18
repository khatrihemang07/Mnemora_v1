import ArrowUpRight from '~icons/lucide/arrow-up-right';
import CalendarClock from '~icons/lucide/calendar-clock';
import Check from '~icons/lucide/check';
import CircleSlash from '~icons/lucide/circle-slash';
import ListPlus from '~icons/lucide/list-plus';
import Reply from '~icons/lucide/reply';
import Sparkles from '~icons/lucide/sparkles';
import X from '~icons/lucide/x';
import type { NextItem } from '../../lib/ipc/bindings';
import type { MenuItem } from '../../lib/ui/Menu.svelte';
import { alreadyDone, askAI, changeTask, makeTask } from './next-actions';
import { menuActions, type NextAction, type NextContext } from './next-handled';

/** What a row does that only it can: open its boxes and picker. */
export interface RowHooks {
  open?: () => void;
  reply: () => void;
  reschedule: () => void;
  /** Shows the small Task box, for when Todo has no Quick add box to open. */
  taskBox: () => void;
}

/** What each action reads as and does: the row's buttons and the menu both draw from this. */
export function actionItems(
  item: NextItem,
  ctx: NextContext,
  hooks: RowHooks,
): Record<Exclude<NextAction, 'dismiss'>, MenuItem> {
  return {
    open: { label: 'Open', icon: ArrowUpRight, onselect: () => hooks.open?.() },
    reply: { label: 'Reply', icon: Reply, onselect: hooks.reply },
    make_task: {
      label: 'Make it a Task',
      icon: ListPlus,
      // The real Quick add box; the small one here is only for when Todo has none.
      onselect: () => {
        if (!makeTask(item, ctx)) hooks.taskBox();
      },
    },
    already_done: {
      label: 'Already done',
      icon: Check,
      onselect: () => void alreadyDone(item, ctx),
    },
    done: {
      label: 'Done',
      icon: Check,
      onselect: () => void changeTask(item, ctx, { kind: 'done' }),
    },
    reschedule: { label: 'Reschedule', icon: CalendarClock, onselect: hooks.reschedule },
    wont_do: {
      label: 'Won\u2019t do',
      icon: CircleSlash,
      onselect: () => void changeTask(item, ctx, { kind: 'wont_do' }),
    },
    ask: { label: 'Ask AI', icon: Sparkles, onselect: () => void askAI(item, ctx) },
  };
}

/** The right-click and long-press menu, in order, with Dismiss last after a hairline. */
export function menuItems(
  item: NextItem,
  items: Record<Exclude<NextAction, 'dismiss'>, MenuItem>,
  ondismiss: (() => void) | undefined,
  hasOpen: boolean,
): MenuItem[] {
  return menuActions(item, { canDismiss: !!ondismiss, hasOpen }).flatMap((action): MenuItem[] => {
    if (action !== 'dismiss') return [items[action]];
    return ondismiss
      ? [{ label: 'Dismiss', icon: X, separatorBefore: true, onselect: ondismiss }]
      : [];
  });
}
