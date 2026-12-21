import type { GroupKey, Task, TodoList } from '../../lib/ipc/bindings';
import { cssPx } from '../../lib/ui/css-px';
import { notify } from '../../lib/ui/toast';
import { adoptSummary } from './arrange';
import {
  autoScrollSpeed,
  insertIndex,
  isSamePlace,
  type Neighbours,
  neighboursAt,
  pointInBox,
  type RowBox,
} from './drag-math';
import {
  type IndentPlace,
  indentPlace,
  outdentPlace,
  placeAt,
  samePlace,
  stepAmongSiblings,
  type TreeRow,
  targetDepth,
} from './indent-math';
import { placeList } from './list-actions';
import { dropTaskOnTarget, placeTask, reparentTo, toggleCollapsed } from './task-actions';
import { taskRows } from './task-keys.svelte';
import { subtreeIds } from './tree';

/** How many frames a keyboard move waits for the rows to be drawn again. */
const REDRAW_FRAMES = 30;

/** How far the pointer travels before a press becomes a drag. */
const DRAG_SLOP_PX = 5;
/** A finger jitters more than a mouse: it needs a longer move before the held row lifts. */
const TOUCH_DRAG_SLOP_PX = 10;
/** Controls inside a row that keep their own clicks: a press on them never starts a drag. */
const NO_DRAG = 'button, a, input, textarea, select, [contenteditable="true"], [data-no-drag]';

/** What is being dragged. */
type Item = { kind: 'task'; task: Task } | { kind: 'list'; list: TodoList };

/** A row of a view on screen: where it is and how deep it sits. */
interface TreeBox extends RowBox, TreeRow {}

/** Where it would land if released now. */
type Drop =
  | {
      kind: 'place';
      groupEl: HTMLElement;
      place: IndentPlace;
      /** The parent it has now, as the rows show it. */
      parent: string | null;
      adopt: GroupKey[];
      same: boolean;
    }
  | { kind: 'target'; target: string }
  | { kind: 'list-place'; place: Neighbours; same: boolean };

/** The line that shows where a drop would land: viewport coordinates. */
export interface DropLine {
  left: number;
  top: number;
  width: number;
}

/**
 * Dragging Tasks (and Lists in the Lists menu) by pointer. A press on a row becomes a drag after a
 * few pixels; a floating label follows the pointer, a line shows the place, and the Inbox or Today
 * segment or a List in the Lists menu lights up when the pointer is over it. Releasing drops:
 * between two neighbours of the manual order, into the group under the pointer (which adopts its
 * day, Priority or List), or on a target. Esc cancels. Nothing here knows how a view is laid out beyond the `data-*`
 * markers its markup carries:
 *
 * - `data-task-group` + `data-adopt` (JSON `GroupKey[]`) on a group's container; `data-drag="off"`
 *   while the group is sorted; `data-indent="off"` where Sub-tasks are listed flat (Today, Upcoming);
 *   `data-task-row="‹id›"` + `data-task-depth` on its rows; `data-group-end` where its "+ New task" row sits.
 *
 * Sub-tasks (ADR 0029): the pointer's sideways travel since the press picks the level of the drop,
 * one `--indent-step` per level (`indent-math.ts`): right is a Sub-task of the row above, left goes up
 * a level, and the line is drawn at that level. The Task's own Sub-tasks come along and are not
 * drop places. Dropping under another parent is `todo_task_reparent`, else a plain reorder among
 * siblings.
 * - `data-drop-nav` (`inbox`, `today` or `list:‹id›`) on a bar segment or a Lists menu row that takes Tasks.
 * - `data-drag-hover` (any name) on something that reacts to a held Task resting on it (the
 *   "Lists ▾" button opens its menu); `hover` carries that name while the pointer is over it.
 * - `data-list-tree` on the Lists menu's Lists, `data-list-row="‹id›"` on each draggable List.
 */
class DragController {
  item = $state.raw<Item | null>(null);
  x = $state(0);
  y = $state(0);
  line = $state.raw<DropLine | null>(null);
  /** The drop target under the pointer: `inbox`, `today` or `list:‹id›`. */
  nav = $state<string | null>(null);
  /** The `data-drag-hover` area under the pointer while a Task is held, or null. */
  hover = $state<string | null>(null);
  /** What a drop here would change about the Task, in words. */
  summary = $state<string | null>(null);
  /** The ids lifted with the Task: itself and its Sub-tasks, dimmed while it is held. */
  carried = $state.raw<ReadonlySet<string>>(new Set());

  /** What the labels need: today and the Lists by id. Set by the page that shows the rows. */
  context: { today: string; lists: ReadonlyMap<string, TodoList> } = {
    today: '',
    lists: new Map(),
  };

  #origin: { x: number; y: number } | null = null;
  /** One level of indent in px, read when the drag starts. */
  #step = 20;
  /** Set while a held finger (not a mouse) owns the press: what a lift without moving does. */
  #tap: (() => void) | null = null;
  #canDrag = true;
  #pending: Item | null = null;
  #drop: Drop | null = null;
  #scroller: HTMLElement | null = null;
  /** The Dialog the press was inside (the Task modal's Sub-tasks): only things inside it take the drop. */
  #dialog: Element | null = null;
  #frame = 0;

  get active(): boolean {
    return this.item !== null;
  }

  /** The id of what is being dragged, for the row to dim itself. */
  get draggedId(): string | null {
    return this.item?.kind === 'task' ? this.item.task.id : (this.item?.list.id ?? null);
  }

  /** Whether a row is lifted with the dragged Task: the Task itself or one of its Sub-tasks. */
  isDragged(id: string): boolean {
    return this.carried.has(id);
  }

  /** A press on a Task's row: starts a drag once the pointer has moved. */
  pressTask(e: PointerEvent, task: Task): void {
    this.#press(e, { kind: 'task', task });
  }

  /** A press on a List in the sidebar (its row is itself a button, so no control inside is checked). */
  pressList(e: PointerEvent, list: TodoList): void {
    this.#press(e, { kind: 'list', list }, false);
  }

  /**
   * A finger held on a Task's row long enough: it is picked up. Moving more than a few pixels
   * drags it (the page stops scrolling under the finger); lifting without moving calls `ontap`
   * (the row opens its menu), and a cancelled touch does nothing.
   */
  armTouch(e: PointerEvent, task: Task, ontap: () => void, canDrag: boolean): void {
    if (this.#pending || this.item) return;
    this.#tap = ontap;
    this.#canDrag = canDrag;
    this.#hold(e, { kind: 'task', task });
  }

  #press(e: PointerEvent, item: Item, guard = true): void {
    if (e.button !== 0 || e.pointerType === 'touch' || this.#pending || this.item) return;
    if (guard && e.target instanceof Element && e.target.closest(NO_DRAG)) return;
    this.#hold(e, item);
  }

  #hold(e: PointerEvent, item: Item): void {
    this.#pending = item;
    this.#origin = { x: e.clientX, y: e.clientY };
    this.x = e.clientX;
    this.y = e.clientY;
    this.#scroller = e.target instanceof Element ? scrollerOf(e.target) : null;
    this.#dialog = e.target instanceof Element ? e.target.closest('[role="dialog"]') : null;
    window.addEventListener('pointermove', this.#move);
    window.addEventListener('pointerup', this.#up);
    window.addEventListener('pointercancel', this.#cancel);
    window.addEventListener('keydown', this.#key, true);
    // A held finger must not scroll the page: the first touchmove is still cancellable.
    window.addEventListener('touchmove', this.#hold_scroll, { passive: false });
  }

  #hold_scroll = (e: TouchEvent): void => {
    if (this.#tap) e.preventDefault();
  };

  #move = (e: PointerEvent): void => {
    this.x = e.clientX;
    this.y = e.clientY;
    if (!this.item) {
      const o = this.#origin;
      if (
        !o ||
        Math.hypot(e.clientX - o.x, e.clientY - o.y) <
          (this.#tap ? TOUCH_DRAG_SLOP_PX : DRAG_SLOP_PX)
      )
        return;
      // A row that cannot be arranged just lets go when the finger moves.
      if (this.#tap && !this.#canDrag) {
        this.#end();
        return;
      }
      this.#start();
    }
    this.#resolve();
  };

  #start(): void {
    this.item = this.#pending;
    this.#step = indentStep();
    this.carried = carriedBy(this.item);
    document.body.dataset.dragging = '';
    window.getSelection()?.removeAllRanges();
    // The click that ends a drag must not open the Task under it.
    window.addEventListener('click', swallow, true);
    this.#loop();
  }

  /** Scrolls the page while the pointer is held near its top or bottom edge. */
  #loop = (): void => {
    this.#frame = requestAnimationFrame(() => {
      const box = this.#scroller?.getBoundingClientRect();
      // Only while the pointer is over the page itself: not on the bar above it, a target or a menu.
      if (this.#scroller && box && this.#overScroller(box)) {
        const speed = autoScrollSpeed(this.y, box.top, box.bottom);
        if (speed !== 0) {
          this.#scroller.scrollTop += speed;
          this.#resolve();
        }
      }
      if (this.item) this.#loop();
    });
  };

  /** The pointer is inside the scroller's box and the topmost thing there belongs to it. */
  #overScroller(box: DOMRect): boolean {
    if (this.nav !== null || this.hover !== null || !pointInBox(this.x, this.y, box)) return false;
    const top = document.elementFromPoint(this.x, this.y);
    return top !== null && (this.#scroller?.contains(top) ?? false);
  }

  #resolve(): void {
    if (!this.item) return;
    // A drag that began in a Dialog cannot land on the page behind its scrim.
    const dialog = this.#dialog;
    const hits = document
      .elementsFromPoint(this.x, this.y)
      .filter((el) => !dialog || dialog.contains(el));
    this.nav = null;
    // Only a held Task rests on things (a List being reordered does not open the menu again).
    this.hover =
      this.item.kind !== 'task'
        ? null
        : (hits.find((el): el is HTMLElement => el instanceof HTMLElement && !!el.dataset.dragHover)
            ?.dataset.dragHover ?? null);
    this.line = null;
    this.summary = null;
    this.#drop = null;
    if (this.item.kind === 'list') {
      this.#resolveList(this.item.list);
      return;
    }
    const nav = hits.find(
      (el): el is HTMLElement => el instanceof HTMLElement && !!el.dataset.dropNav,
    );
    if (nav?.dataset.dropNav) {
      this.nav = nav.dataset.dropNav;
      this.#drop = { kind: 'target', target: nav.dataset.dropNav };
      this.summary = this.#targetSummary(nav.dataset.dropNav);
      return;
    }
    this.#resolveTask(this.item.task);
  }

  #resolveTask(task: Task): void {
    const groups = [...document.querySelectorAll<HTMLElement>('[data-task-group]')].filter(
      (g) => g.dataset.drag !== 'off' && (!this.#dialog || this.#dialog.contains(g)),
    );
    let best: { el: HTMLElement; gap: number } | null = null;
    for (const el of groups) {
      const r = el.getBoundingClientRect();
      if (this.x < r.left - 24 || this.x > r.right + 24) continue;
      const gap = this.y < r.top ? r.top - this.y : this.y > r.bottom ? this.y - r.bottom : 0;
      if (gap <= 28 && (!best || gap < best.gap)) best = { el, gap };
    }
    if (!best) return;
    const groupEl = best.el;
    const all = rowBoxes(groupEl);
    // The Task's own Sub-tasks come along: they are neither places to drop nor rows to measure.
    const own = new Set(subtreeIds(all, task.id));
    const rows = all.filter((r) => !own.has(r.id));
    const index = insertIndex(rows, this.y);
    const adopt = JSON.parse(groupEl.dataset.adopt ?? '[]') as GroupKey[];
    const at = all.findIndex((r) => r.id === task.id);
    const sameGroup = at >= 0;
    // Sideways travel picks the level, where Sub-tasks nest; elsewhere the level stays as it is.
    const indents = groupEl.dataset.indent !== 'off';
    const dx = indents && this.#origin ? this.x - this.#origin.x : 0;
    const ownDepth = indents ? task.depth : 0;
    const depth = targetDepth(rows, index, ownDepth, dx, this.#step);
    const place = placeAt(rows, index, depth);
    const was = sameGroup ? placeAt(rows, at, ownDepth) : null;
    const same =
      was !== null &&
      samePlace(place, was) &&
      adopt.every((k) => adoptSummary([k], task, this.context) === null);
    const parent = was?.parent ?? (indents ? task.parent_id : null);
    this.#drop = { kind: 'place', groupEl, place, parent, adopt, same };
    this.line = lineAt(groupEl, rows, index, depth, this.#step);
    const moved = !same && place.parent !== parent ? parentWords(place.parent) : null;
    this.summary =
      [adoptSummary(adopt, task, this.context), moved].filter(Boolean).join(' · ') || null;
  }

  #resolveList(list: TodoList): void {
    const tree = document.querySelector<HTMLElement>('[data-list-tree]');
    if (!tree) return;
    const t = tree.getBoundingClientRect();
    if (this.x < t.left || this.x > t.right || this.y < t.top - 16 || this.y > t.bottom + 16)
      return;
    const all = [...tree.querySelectorAll<HTMLElement>('[data-list-row]')].map(boxOf);
    const rows = all.filter((r) => r.id !== list.id);
    const index = insertIndex(rows, this.y);
    const place = neighboursAt(
      rows.map((r) => r.id),
      index,
    );
    const same = isSamePlace(
      all.map((r) => r.id),
      list.id,
      place,
    );
    this.#drop = { kind: 'list-place', place, same };
    const rowRects = [...tree.querySelectorAll<HTMLElement>('[data-list-row]')]
      .filter((el) => el.dataset.listRow !== list.id)
      .map((el) => el.getBoundingClientRect());
    const rect = rowRects[index] ?? rowRects.at(-1);
    if (!rect) return;
    this.line = {
      left: rect.left + 6,
      top: index < rowRects.length ? rect.top : rect.bottom,
      width: rect.width - 12,
    };
  }

  #targetSummary(target: string): string | null {
    if (this.item?.kind !== 'task') return null;
    if (target === 'today') return 'Today';
    if (target === 'inbox') return '📥 Inbox';
    const list = this.context.lists.get(target.slice('list:'.length));
    return list ? [list.emoji, list.name].filter(Boolean).join(' ') : null;
  }

  #up = (): void => {
    const item = this.item;
    const drop = this.#drop;
    const tap = this.item ? null : this.#tap;
    this.#end();
    if (tap) {
      tap();
      return;
    }
    if (!item || !drop) return;
    if (item.kind === 'list' && drop.kind === 'list-place' && !drop.same) {
      void placeList(item.list.id, drop.place.before, drop.place.after);
    } else if (item.kind === 'task' && drop.kind === 'place' && !drop.same) {
      const { parent, before, after } = drop.place;
      // Under another parent: one change moves it (and its Sub-tasks); dropped in a group that
      // adopts something, the group's day, Priority or List follows as a plain reorder.
      if (parent !== drop.parent) {
        void reparentTo(item.task, { parent, before, after }).then(() =>
          drop.adopt.length > 0
            ? placeTask(item.task, { before, after, adopt: drop.adopt })
            : undefined,
        );
      } else void placeTask(item.task, { before, after, adopt: drop.adopt });
    } else if (item.kind === 'task' && drop.kind === 'target') {
      const target = drop.target;
      if (target === 'inbox') void dropTaskOnTarget(item.task, { kind: 'inbox' });
      else if (target === 'today') void dropTaskOnTarget(item.task, { kind: 'today' });
      else {
        const list = this.context.lists.get(target.slice('list:'.length));
        if (list) void dropTaskOnTarget(item.task, { kind: 'list', list });
      }
    }
  };

  #cancel = (): void => this.#end();

  #key = (e: KeyboardEvent): void => {
    if (e.key !== 'Escape') return;
    e.preventDefault();
    e.stopPropagation();
    this.#end();
  };

  #end(): void {
    cancelAnimationFrame(this.#frame);
    window.removeEventListener('pointermove', this.#move);
    window.removeEventListener('pointerup', this.#up);
    window.removeEventListener('pointercancel', this.#cancel);
    window.removeEventListener('keydown', this.#key, true);
    window.removeEventListener('touchmove', this.#hold_scroll);
    this.#tap = null;
    // The click that follows the release is swallowed (it would open the Task); a press that never
    // became a drag lets it through. The click comes before the next task, so drop the guard then.
    if (this.item) setTimeout(() => window.removeEventListener('click', swallow, true), 0);
    delete document.body.dataset.dragging;
    this.item = null;
    this.line = null;
    this.nav = null;
    this.hover = null;
    this.summary = null;
    this.carried = new Set();
    this.#drop = null;
    this.#pending = null;
    this.#origin = null;
    this.#dialog = null;
  }

  /**
   * ⌥↑ / ⌥↓: moves a Task one place within its group. Returns whether it moved. Groups that are
   * sorted (`data-drag="off"`) keep their order.
   */
  keyboardMove(task: Task, dir: -1 | 1): boolean {
    const row = document.querySelector<HTMLElement>(`[data-task-row="${CSS.escape(task.id)}"]`);
    const group = row?.closest<HTMLElement>('[data-task-group]');
    if (!group || group.dataset.drag === 'off') return false;
    // Among its siblings: a Sub-task stays under its parent, and a parent steps over a whole tree.
    const to = stepAmongSiblings(rowBoxes(group), task.id, dir);
    if (!to) return false;
    const adopt: GroupKey[] = [];
    void placeTask(task, { ...to, adopt }).then(() => {
      // The row is re-rendered in its new place: give it focus back.
      requestAnimationFrame(() => {
        document
          .querySelector<HTMLElement>(`[data-task-row="${CSS.escape(task.id)}"] [role="button"]`)
          ?.focus();
      });
    });
    return true;
  }

  /**
   * ⌘] / ⌘[: makes a Task the last Sub-task of the Task above it, or moves a Sub-task up a level,
   * the same change as dragging it sideways. Manual order only. Returns once the row shows its new
   * place, so the caller can put the focus ring back on it.
   */
  async keyboardIndent(task: Task, dir: 'in' | 'out'): Promise<boolean> {
    const group = groupOf(task.id);
    if (!group || group.dataset.indent === 'off') return false;
    if (group.dataset.drag === 'off') {
      notify(dir === 'in' ? 'Sort by Manual to indent' : 'Sort by Manual to outdent');
      return false;
    }
    const placeFor = () =>
      (dir === 'in' ? indentPlace : outdentPlace)(rowBoxes(groupOf(task.id) ?? group), task.id);
    let place = placeFor();
    if (!place) return false;
    // Under a folded Task its Sub-tasks are hidden: unfold it, so the Task lands after the last one.
    const under = place.parent !== null && dir === 'in' ? taskRows.get(place.parent) : null;
    if (under?.collapsed && under.child_total > 0) {
      await toggleCollapsed(under);
      await rowsAfter(() => nextRowId(under.id) !== task.id);
      place = placeFor();
      if (!place) return false;
    }
    const { parent, before, after } = place;
    await reparentTo(task, { parent, before, after });
    await rowsAfter(() => rowDepth(task.id) === place.depth);
    return true;
  }
}

/** The group (list of rows) a Task's row is in. */
const groupOf = (id: string): HTMLElement | null =>
  document
    .querySelector<HTMLElement>(`[data-task-row="${CSS.escape(id)}"]`)
    ?.closest<HTMLElement>('[data-task-group]') ?? null;

const rowDepth = (id: string): number | null => {
  const row = document.querySelector<HTMLElement>(`[data-task-row="${CSS.escape(id)}"]`);
  return row ? Number(row.dataset.taskDepth ?? 0) : null;
};

/** The id of the row right below a Task's row in its group. */
function nextRowId(id: string): string | null {
  const rows = rowBoxes(groupOf(id) ?? document.body);
  const at = rows.findIndex((r) => r.id === id);
  return rows[at + 1]?.id ?? null;
}

/** Waits (a few frames at most) for the page to draw what a change did. */
async function rowsAfter(done: () => boolean): Promise<void> {
  for (let frame = 0; frame < REDRAW_FRAMES && !done(); frame++) {
    await new Promise((resolve) => requestAnimationFrame(resolve));
  }
}

const swallow = (e: Event): void => {
  e.stopPropagation();
  e.preventDefault();
};

function boxOf(el: HTMLElement): TreeBox {
  const r = el.getBoundingClientRect();
  return {
    id: el.dataset.taskRow ?? el.dataset.listRow ?? '',
    top: r.top,
    bottom: r.bottom,
    depth: Number(el.dataset.taskDepth ?? 0),
  };
}

/** A group's rows, top to bottom. */
function rowBoxes(groupEl: HTMLElement): TreeBox[] {
  return [...groupEl.querySelectorAll<HTMLElement>('[data-task-row]')].map(boxOf);
}

/** One level of indent in px (`--indent-step`). */
function indentStep(): number {
  return cssPx('var(--indent-step)') || 20;
}

/** What is lifted with the item: a Task and its Sub-tasks on screen. */
function carriedBy(item: Item | null): ReadonlySet<string> {
  if (item?.kind !== 'task') return new Set();
  const group = document
    .querySelector<HTMLElement>(`[data-task-row="${CSS.escape(item.task.id)}"]`)
    ?.closest<HTMLElement>('[data-task-group]');
  return new Set(group ? subtreeIds(rowBoxes(group), item.task.id) : [item.task.id]);
}

/** What the drop summary says about a parent: its title, or top level. */
function parentWords(parent: string | null): string {
  if (parent === null) return 'Top level';
  const title = taskRows.get(parent)?.title;
  return title ? `Sub-task of ${title}` : 'Sub-task';
}

/**
 * The line for a drop at `index` among `rows` in a group, on level `depth`: above that row, or
 * after the last, starting one indent step further in for each level.
 */
function lineAt(
  groupEl: HTMLElement,
  rows: RowBox[],
  index: number,
  depth: number,
  step: number,
): DropLine {
  const rowEls = [...groupEl.querySelectorAll<HTMLElement>('[data-task-row]')];
  const g = groupEl.getBoundingClientRect();
  const firstEl = rowEls[0];
  const first = firstEl?.getBoundingClientRect() ?? g;
  // The first row may itself be indented: the column's edge is its left minus its own steps.
  const edge = first.left - Number(firstEl?.dataset.taskDepth ?? 0) * step;
  const visible = rows.map((r) => r.id);
  const el = rowEls.filter((r) => visible.includes(r.dataset.taskRow ?? ''));
  const at = el[index]?.getBoundingClientRect();
  const last = el.at(-1)?.getBoundingClientRect();
  const end = groupEl.querySelector('[data-group-end]')?.getBoundingClientRect();
  const top = at ? at.top : last ? last.bottom : (end?.top ?? g.bottom);
  // Rows reach 10px past the column (ListRow); the line keeps its inset inside the column.
  return {
    left: edge + 16 + depth * step,
    top,
    width: first.width + (first.left - edge) - 32 - depth * step,
  };
}

/** The nearest ancestor that scrolls vertically. */
function scrollerOf(el: Element): HTMLElement | null {
  for (let p = el.parentElement; p; p = p.parentElement) {
    const overflow = getComputedStyle(p).overflowY;
    if (overflow === 'auto' || overflow === 'scroll') return p;
  }
  return null;
}

export const drag = new DragController();
