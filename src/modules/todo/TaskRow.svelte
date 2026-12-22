<!--
  TaskRow: one Task in a list: the diamond to tick it (its ring shows the Priority), then its title
  (inline Markdown, wrapping, never cut) and, under it, the first line of its notes, then a meta line
  with its date and time (Today green, Tomorrow amber, the week ahead violet, Overdue red, as the Task sheet's When row; a time already behind us red), its Repeat, the
  Checklist progress "1/3" and the number of comments. Clicking the title (or Enter on it) opens the
  Task sheet. On hover (not on a phone) a ⠿ handle shows in the left gutter (it is the mouse drag's grip) and, beside ⋯, the
  smart day (Today, or Tomorrow when it is due today), ✎ Quick edit, 📅 When… and 💬 Comment, in that order. The meta
  line reads date · ⤷ n/m Sub-tasks · 💬 count, then our extras (time, Repeat, checklist; see row-meta.ts) on desktop.
  In Today and Upcoming on desktop (`dateView`) a Sub-task is a plain row, with no "↳ Parent" line; a parent's "⤷n/m ›" chip lists
  all its Sub-tasks under it (⌄ while open; any date, `InlineSubtasks`; kept for the session across Today and Upcoming, the stored fold is untouched) and a Sub-task with children of its own shows "⤷n/m ›", which opens it (in the Task modal's rows a plain "⤷n/m"). A done Sub-task under an open parent stays in the tree, greyed and struck through, with its filled tick (`nested`: the Task modal's rows, whose `depth` is 0). The menu (⋯, right-click,
  long-press on a phone) holds Open, Quick edit (E: the row becomes the capture box), When…, Priority…, Move to list…,
  Won't do (Skip to ‹date› on a repeating Task: it moves on and records no occurrence) and Delete. The
  keys (E, D, T, M, 1 to 4, Space, ⇧Space, ↵, ⌫) act on the focused row only, never on one the
  pointer merely rests on (see task-keymap.ts); ⌥↵ or ⇧F10 opens the menu. Tab stops once per row
  (the title); with it focused, Tab steps through the row's buttons. The keyboard selection (taskFocus) gives the
  row it is on the ListRow's active look: the hover tint and the focus outline. In search results `lit` tints the matched words of the title and `snippet` shows the
  note or Comment line that matched, in place of the first line of the notes. A done occurrence shows "↻ occurrence";
  a Won't do Task shows ⊗ and "Won't do" with the time. `hideDate` leaves the date out where the
  group already says it (Today, an Upcoming day). `list` shows the Task's List at the right, for
  views that mix Lists. A done Task is struck through, shows when it was done, and its diamond
  brings it back. An open row of a view that can be arranged (`draggable`) is dragged by its whole
  body with the mouse, to reorder it, to another group or onto the sidebar (see drag.svelte.ts).
-->
<script lang="ts">
  import Calendar from '~icons/lucide/calendar';
  import Check from '~icons/lucide/check';
  import CircleX from '~icons/lucide/circle-x';
  import ChevronDown from '~icons/lucide/chevron-down';
  import ChevronRight from '~icons/lucide/chevron-right';
  import Clock from '~icons/lucide/clock';
  import CornerDownRight from '~icons/lucide/corner-down-right';
  import Flag from '~icons/lucide/flag';
  import GripVertical from '~icons/lucide/grip-vertical';
  import FolderInput from '~icons/lucide/folder-input';
  import ListChecks from '~icons/lucide/list-checks';
  import MessageSquare from '~icons/lucide/message-square';
  import StickyNote from '~icons/lucide/sticky-note';
  import PencilLine from '~icons/lucide/pencil-line';
  import Repeat from '~icons/lucide/repeat';
  import SkipForward from '~icons/lucide/skip-forward';
  import SquarePen from '~icons/lucide/square-pen';
  import Trash2 from '~icons/lucide/trash-2';
  import type { SnippetSource, Span, Task, TodoList } from '../../lib/ipc/bindings';
  import ListRow from '../../lib/ui/ListRow.svelte';
  import MarkdownInline from '../../lib/ui/MarkdownInline.svelte';
  import Menu, { type MenuAnchor, type MenuItem } from '../../lib/ui/Menu.svelte';
  import TaskCheckbox from '../../lib/ui/TaskCheckbox.svelte';
  import TaskRowHoverActions from './TaskRowHoverActions.svelte';
  import { formatHm } from '../../lib/ui/when-time';
  import { nextDue, repeatLabel } from '../../lib/ui/when-repeat';
  import CaptureBox from './CaptureBox.svelte';
  import { claimGesture } from '../../lib/pager-guard';
  import { rowStops } from '../../lib/row-stops';
  import { todoClock } from './clock.svelte';
  import { smartDay } from './smart-day';
  import { closedTime, isOverdue, nextText, taskRepeat, timePassed, WHEN_TONE_TEXT, whenLook } from './dates';
  import ListGlyph from './ListGlyph.svelte';
  import ListPicker from './ListPicker.svelte';
  import { drag } from './drag.svelte';
  import Tooltip from '../../lib/ui/Tooltip.svelte';
  import { childrenAction, foldInGutter, listAtRight, metaOrder, subtaskChip } from './row-meta';
  import { openSubtasks } from './subtasks-open.svelte';
  import { VIEW_ICONS } from './view-icons';
  import InlineSubtasks from './InlineSubtasks.svelte';
  import { viewport } from '../../lib/viewport.svelte';
  import { showsParentLine } from './tree';
  import { checklistProgress, notePreview, plainTitle } from './notes';
  import PriorityMenu from './PriorityMenu.svelte';
  import { todoPrefs } from './prefs.svelte';
  import {
    deleteTaskWithUndo,
    toggleCollapsed,
    moveTaskTo,
    setTaskPriority,
    setTaskWhen,
    skipRepeating,
    wontDoTask,
  } from './task-actions';
  import { quickEditing } from './quick-edit.svelte';
  import { taskFocus } from './task-focus.svelte';
  import { taskRows } from './task-keys.svelte';
  import { taskSheet } from './task-sheet.svelte';
  import { RowTouch } from './row-touch.svelte';
  import { priorityTone } from './tasks';
  import WhenHost from './WhenHost.svelte';

  interface Props {
    task: Task;
    ontick: (task: Task) => void;
    /** Ticking a done Task's diamond. */
    onuntick?: (task: Task) => void;
    hideDate?: boolean;
    /** Today or Upcoming on desktop: a parent's count toggles all its Sub-tasks inline (view-local), a Sub-task's opens it. */
    dateView?: boolean;
    /** This row is shown inline under its parent in a date view. */
    inline?: boolean;
    /** The row is a Sub-task listed under its parent whatever its `depth` (the Task modal, a date view's expanded parent): a done one is greyed. */
    nested?: boolean;
    /** A completed Task kept inline under the Inbox or a List: greyed like a done Sub-task. */
    completed?: boolean;
    list?: TodoList | null;
    /** Desktop Today and Upcoming: a Task with no List shows "Inbox" where the others show theirs. */
    listed?: boolean;
    /** The mouse can pick the row up (an open Task in a view that can be arranged). */
    draggable?: boolean;
    /** Search results: the matched words of the title, folded. */
    lit?: ReadonlySet<string>;
    /** Search results: the note or Comment line that matched, under the title. */
    snippet?: { spans: Span[]; source: SnippetSource };
    /** Where the row sits: in a list, or in the Task modal's Sub-tasks (opening from it steps among siblings). */
    via?: 'list' | 'modal';
  }
  let {
    task,
    ontick,
    onuntick,
    hideDate = false,
    dateView = false,
    inline = false,
    nested = false,
    completed = false,
    list = null,
    listed = false,
    draggable = false,
    lit,
    snippet,
    via = 'list',
  }: Props = $props();

  let row = $state<HTMLElement | null>(null);
  let more = $state<HTMLButtonElement | null>(null);
  let whenButton = $state<HTMLButtonElement | null>(null);
  let menuOpen = $state(false);
  let menuAnchor = $state.raw<MenuAnchor | null>(null);
  let pickerOpen = $state(false);
  let whenOpen = $state(false);
  let priorityOpen = $state(false);

  // The Task keys find this row, and the pickers D and M open, through the registry.
  $effect(() =>
    taskRows.register(task, {
      when: () => (whenOpen = true),
      moveToList: () => (pickerOpen = true),
    }),
  );
  const order = $derived(metaOrder(viewport.isPhone));
  const ringed = $derived(taskFocus.id === task.id);

  /** Focus that arrived by keyboard puts the ring on this row; a click does not. */
  function onfocusin(e: FocusEvent) {
    const target = e.target as Element;
    if (target.matches(':focus-visible')) taskFocus.id = task.id;
  }

  const isOpen = $derived(task.state === 'open');
  const quickEditOpen = $derived(quickEditing.id === task.id && task.state === 'open');
  const wont = $derived(task.state === 'wont');
  /** A done Sub-task kept under its parent, or a completed Task kept inline: greyed on desktop. */
  const greyed = $derived(task.state === 'done' && (task.depth > 0 || nested || completed));
  /** What the "⤷ 1/3" count does here: fold the stored way, toggle Sub-tasks inline, or open the Sub-task. */
  const countAction = $derived(
    childrenAction(task, { dateView, phone: viewport.isPhone, inline, modal: via === 'modal' }),
  );
  const parentOfRows = $derived(countAction !== null);
  /** Desktop Inbox and Lists: the fold chevron sits in the left gutter before the tick, not in the meta line. */
  const gutterFold = $derived(foldInGutter(countAction, viewport.isPhone));
  /** Desktop: the List (or Inbox) at the right of the meta line. */
  const listRight = $derived(listAtRight(list, listed, viewport.isPhone));
  const InboxIcon = VIEW_ICONS.inbox;
  /** Date views: all this parent's Sub-tasks shown under it. Not the stored fold. */
  const expanded = $derived(openSubtasks.has(task.id));
  /** A Sub-task shown without its parent above it: Today, Upcoming, another group. */
  const parentLine = $derived(showsParentLine(task, viewport.isPhone));
  /** A Sub-task cannot change List on its own: it follows its parent. */
  const followsParent = $derived(task.parent_title !== null);
  const preview = $derived(notePreview(task.notes));
  const steps = $derived(checklistProgress(task.notes));
  const overdue = $derived(isOverdue(task, todoClock.today));
  const smart = $derived(smartDay(task.due_date, todoClock.today));
  const late = $derived(timePassed(task, todoClock.today, todoClock.hm));
  const tone = $derived(
    isOpen && task.priority < 4 ? priorityTone(task.priority) : overdue ? 'overdue' : 'plain',
  );
  const showDate = $derived(isOpen && task.due_date !== null && !hideDate);
  const showTime = $derived(isOpen && task.due_time !== null);
  const repeat = $derived(isOpen ? taskRepeat(task) : null);
  const occurrence = $derived(task.state === 'done' && task.repeat_of !== null);
  /** Where "Skip" would send the Task. */
  const skipTo = $derived(
    repeat && task.due_date ? nextDue(repeat, task.due_date, todoClock.today) : null,
  );
  const closed = $derived(
    task.state !== 'open' && task.closed_at !== null
      ? closedTime(task.closed_at, todoPrefs.timeFormat)
      : null,
  );
  /** The row has a meta line under its title. */
  const hasMeta = $derived(
    Boolean(
      showDate ||
        showTime ||
        closed ||
        repeat ||
        occurrence ||
        steps ||
        parentOfRows ||
        task.comment_count > 0 ||
        listRight,
    ),
  );
  /** A Notes preview or a search snippet makes a two-line row as a meta line does. */
  const secondLine = $derived(Boolean(snippet || preview));

  // The menu hands focus back as it closes; what it opens comes after that.
  const afterMenu = (open: () => void) => () => void Promise.resolve().then(open);

  const items = $derived<MenuItem[]>([
    {
      label: 'Open',
      icon: SquarePen,
      shortcut: '↵',
      onselect: () => taskSheet.open(task.id, via),
    },
    ...(isOpen
      ? [
          {
            label: 'Quick edit',
            icon: PencilLine,
            shortcut: 'E',
            onselect: afterMenu(() => quickEditing.start(task.id)),
          },
        ]
      : []),
    ...(isOpen
      ? [
          {
            label: 'When…',
            icon: Calendar,
            shortcut: 'D',
            separatorBefore: true,
            onselect: afterMenu(() => (whenOpen = true)),
          },
          {
            label: 'Priority…',
            icon: Flag,
            shortcut: '1–4',
            onselect: afterMenu(() => (priorityOpen = true)),
          },
        ]
      : []),
    ...(followsParent
      ? []
      : [
          {
            label: 'Move to list…',
            icon: FolderInput,
            shortcut: 'M',
            separatorBefore: !isOpen,
            onselect: afterMenu(() => (pickerOpen = true)),
          },
        ]),
    ...(skipTo
      ? [
          {
            label: `Skip to ${nextText(skipTo, todoClock.today)}`,
            icon: SkipForward,
            shortcut: '⇧Space',
            onselect: () => void skipRepeating(task),
          },
        ]
      : isOpen
        ? [
            {
              label: 'Won’t do',
              icon: CircleX,
              shortcut: '⇧Space',
              onselect: () => void wontDoTask(task),
            },
          ]
        : []),
    {
      label: 'Delete',
      icon: Trash2,
      shortcut: '⌫',
      danger: true,
      separatorBefore: true,
      onselect: () => void deleteTask(),
    },
  ]);

  const openSheet = () => taskSheet.open(task.id, via);

  /** Deleting hands the ring to the next row, as the Journal does. */
  async function deleteTask() {
    const next = ringed ? taskFocus.neighbour(task.id) : null;
    if ((await deleteTaskWithUndo(task)) && ringed) taskFocus.keepAfter(task.id, next);
  }

  function openMenu(anchor: MenuAnchor) {
    menuAnchor = anchor;
    menuOpen = true;
  }

  function oncontextmenu(e: MouseEvent) {
    e.preventDefault();
    // A finger held on the row asks for this too (Android's long-press): the hold has its own menu.
    if (touch.touching) return;
    // The keyboard's menu key reports no position: hang it off the row.
    openMenu(e.clientX === 0 && e.clientY === 0 && row ? row : { x: e.clientX, y: e.clientY });
  }

  // A finger: hold to lift the row, then lift the finger for the menu or move it to drag the row
  // into place. A sideways swipe is not the row's: it belongs to the views swipe or the Module pager.
  const touch = new RowTouch({
    onhold: (e) => {
      // A lifted row's release is the menu or the drop, never a Module swipe: tell the pager.
      claimGesture(row);
      drag.armTouch(e, task, () => openMenu({ x: e.clientX, y: e.clientY }), draggable && isOpen);
    },
  });
  const touchLike = (e: PointerEvent) => e.pointerType === 'touch' || e.pointerType === 'pen';

</script>

{#if quickEditOpen}
  <CaptureBox
    mode="edit"
    {task}
    class="-mx-0.5 my-1 phone:mx-0"
    onclose={() => quickEditing.stop()}
    onsaved={() => quickEditing.stop()}
  />
{:else}
<ListRow padded={false} active={ringed} flat={!viewport.isPhone}>
<div
  bind:this={row}
  role="presentation"
  data-task-row={task.id}
  {oncontextmenu}
  {onfocusin}
  {@attach rowStops({
    // The modal's Sub-tasks are a list of their own: one Tab stop, and ↑ ↓ walk its rows.
    group: via === 'modal' ? 'task-modal' : 'task',
    walk: via === 'modal' ? { scope: '[data-subtask-rows]' } : undefined,
    onmenu: () => {
      const title = row?.querySelector<HTMLElement>('[data-row-home]');
      if (title) openMenu(title);
    },
  })}
  onclickcapture={(e) => {
    if (!touch.swallowsClick) return;
    e.stopPropagation();
    e.preventDefault();
  }}
  onpointerdown={(e) => {
    if (!touchLike(e)) {
      if (draggable && isOpen) drag.pressTask(e, task);
    } else touch.down(e);
  }}
  onpointermove={(e) => touchLike(e) && touch.move(e)}
  onpointerup={(e) => touchLike(e) && touch.up(e)}
  onpointercancel={() => touch.cancel()}
  class="group grid grid-cols-[26px_1fr_auto] items-start gap-x-2 rounded-md px-2.5 py-2 desktop:relative desktop:grid-cols-[26px_1fr] desktop:rounded-sm desktop:px-0 desktop:py-2.25 {hasMeta || secondLine ? 'desktop:min-h-15' : 'desktop:min-h-11'} transition-[background-color] duration-(--dur) ease-out
    phone:grid-cols-[30px_1fr_auto] phone:py-2.5 phone:touch-pan-y phone:select-none phone:[-webkit-touch-callout:none]
    {touch.lifted ? 'bg-hover shadow-card' : ''} {drag.isDragged(task.id) ? 'opacity-40' : ''}"
  style:margin-left={task.depth > 0 ? `calc(var(--indent-step) * ${task.depth})` : undefined}
  data-task-depth={task.depth}
>
  {#if draggable && isOpen}
    <!-- The grip is only a sign: a press on it reaches the row, whose drag does the work. -->
    <span
      aria-hidden="true"
      class="absolute top-2 -left-5 desktop:top-2.75 desktop:-left-9 grid h-5 w-4 cursor-grab place-items-center text-faint opacity-0 transition-opacity duration-(--dur) ease-out group-hover:opacity-100 phone:hidden"
    >
      <GripVertical class="size-4" />
    </span>
  {/if}
  {#if gutterFold}
    <button
      type="button"
      aria-expanded={!task.collapsed}
      aria-label="{task.collapsed ? 'Show' : 'Hide'} sub-tasks of {plainTitle(task.title)}, {task.child_done} of {task.child_total} done"
      title={task.collapsed ? 'Show sub-tasks' : 'Hide sub-tasks'}
      onclick={() => void toggleCollapsed(task)}
      class="absolute top-2.75 -left-5 grid size-5 cursor-pointer place-items-center rounded-sm text-faint transition-colors duration-(--dur) ease-out hover:text-ink"
    >
      {#if task.collapsed}<ChevronRight class="size-4" />{:else}<ChevronDown class="size-4" />{/if}
    </button>
  {/if}
  <TaskCheckbox
    checked={!isOpen}
    {wont}
    label={isOpen ? `Complete ${plainTitle(task.title)}` : `Reopen ${plainTitle(task.title)}`}
    {tone}
    strong={ringed}
    onchange={() => (isOpen ? ontick(task) : onuntick?.(task))}
    muted={greyed && !viewport.isPhone}
    class="mt-px desktop:-mt-px {greyed ? 'desktop:opacity-(--greyed-opacity)' : ''}"
  />
  <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_noninteractive_tabindex -- Enter is handled by the key map; the title may hold links, so it is not a button element -->
  <div
    class="min-w-0 cursor-pointer pt-px {greyed ? 'desktop:opacity-(--greyed-opacity)' : ''}"
    data-bare
    data-row-home
    role="button"
    tabindex="0"
    aria-label="Open {plainTitle(task.title)}"
    onclick={(e) => !window.getSelection()?.toString() && !(e.target as Element).closest('a, button') && openSheet()}
  >
    {#if parentLine}
      <div class="mb-px flex items-center gap-1 truncate text-xs leading-[1.4] text-faint" title="Sub-task of {plainTitle(task.parent_title ?? '')}">
        <CornerDownRight class="size-3 shrink-0" />
        <span class="truncate">{plainTitle(task.parent_title ?? '')}</span>
      </div>
    {/if}
    <span
      class="line-clamp-4 font-content leading-[1.45] [overflow-wrap:anywhere] {isOpen ? '' : wont ? 'text-faint line-through' : 'text-muted line-through'}"
    >
      <MarkdownInline source={task.title} {lit} />
    </span>
    {#if snippet}
      <div class="mt-px flex items-center gap-1 truncate text-[0.78rem] leading-[1.4] text-faint">
        {#if snippet.source === 'comment'}<MessageSquare class="size-3 shrink-0" />{:else}<StickyNote class="size-3 shrink-0" />{/if}
        <span class="truncate">
          {#each snippet.spans as span, k (k)}{#if span.matched}<mark class="rounded-[3px] bg-[color-mix(in_oklch,var(--hue-todo)_28%,transparent)] px-px text-inherit">{span.text}</mark>{:else}{span.text}{/if}{/each}
        </span>
      </div>
    {:else if preview}
      <div class="mt-px truncate text-[0.78rem] leading-[1.4] text-faint">{preview}</div>
    {/if}
    {#if hasMeta}
      <div class="mt-px desktop:mt-[3px] flex flex-wrap items-center gap-x-2.5 text-xs text-faint">
        {#each order as part (part)}
          {#if part === 'date' && showDate && task.due_date}
            {@const look = whenLook(task.due_date, todoClock.today)}
            <!-- The same words and colours as the Task sheet's When row. -->
            <span class="inline-flex items-center gap-1 {look.tone === 'far' ? '' : WHEN_TONE_TEXT[look.tone]}">
              <Calendar class="size-3" />{look.label}
            </span>
          {/if}
          {#if part === 'time' && showTime && task.due_time}
            <span class="inline-flex items-center gap-1 {overdue || late ? 'text-danger' : ''}">
              <Clock class="size-3" />{formatHm(task.due_time, todoPrefs.timeFormat)}
            </span>
          {/if}
          {#if part === 'repeat' && repeat}
            {#if viewport.isPhone}
              <span class="inline-flex items-center gap-1"><Repeat class="size-3" />{repeatLabel(repeat)}</span>
            {:else}
              <!-- Desktop: the icon alone, tucked after the date; the rule is its tooltip. -->
              <span class="inline-flex items-center {showDate ? '-ml-1.5' : ''}" title={repeatLabel(repeat)}>
                <Repeat class="size-3" /><span class="sr-only">{repeatLabel(repeat)}</span>
              </span>
            {/if}
          {/if}
          {#if part === 'closed' && closed}
            <span class="inline-flex items-center gap-1">
              {#if wont}<CircleX class="size-3" />Won’t do · {closed}{:else}<Check class="size-3" />{closed}{/if}
            </span>
          {/if}
          {#if part === 'occurrence' && occurrence}
            <span class="inline-flex items-center gap-1"><Repeat class="size-3" />occurrence</span>
          {/if}
          {#if part === 'children' && (gutterFold || countAction === 'count')}
            <span class="inline-flex items-center gap-1 desktop:gap-px tabular-nums"><CornerDownRight class="size-3" />{task.child_done}/{task.child_total}</span>
          {:else if part === 'children' && countAction === 'fold'}
            <button
              type="button"
              aria-expanded={!task.collapsed}
              aria-label="{task.collapsed ? 'Show' : 'Hide'} sub-tasks of {plainTitle(task.title)}, {task.child_done} of {task.child_total} done"
              title={task.collapsed ? 'Show sub-tasks' : 'Hide sub-tasks'}
              onclick={(e) => {
                e.stopPropagation();
                void toggleCollapsed(task);
              }}
              class="relative -my-0.5 inline-flex cursor-pointer items-center gap-0.5 desktop:gap-px rounded-sm py-0.5 pr-1 tabular-nums transition-colors duration-(--dur) ease-out hover:text-ink before:absolute before:-inset-x-1 before:top-0 before:-bottom-2.5 before:content-['']"
            >
              {#if task.collapsed}<ChevronRight class="size-3.5" />{:else}<ChevronDown class="size-3.5" />{/if}
              <CornerDownRight class="size-3" />{task.child_done}/{task.child_total}
            </button>
          {:else if part === 'children' && (countAction === 'inline' || countAction === 'open')}
            {@const chip = subtaskChip(countAction, expanded, task)}
            <!-- Date views (desktop only): "⤷0/4 ›", a pill on hover. -->
            <Tooltip label={chip.tip} tone="inverse">
              {#snippet trigger({ props })}
                <button
                  {...props}
                  type="button"
                  aria-expanded={countAction === 'inline' ? expanded : undefined}
                  aria-label="{chip.tip}: {plainTitle(task.title)}"
                  onclick={(e) => {
                    e.stopPropagation();
                    if (countAction === 'inline') openSubtasks.toggle(task.id);
                    else openSheet();
                  }}
                  class="relative -mx-1 -my-0.5 inline-flex cursor-pointer items-center gap-px rounded-sm px-1 py-0.5 tabular-nums transition-colors duration-(--dur) ease-out hover:bg-hover hover:text-ink before:absolute before:-inset-x-1 before:top-0 before:-bottom-2.5 before:content-['']"
                >
                  <CornerDownRight class="size-3" />{chip.text}
                  {#if chip.open}<ChevronDown class="size-3" />{:else}<ChevronRight class="size-3" />{/if}
                </button>
              {/snippet}
            </Tooltip>
          {/if}
          {#if part === 'steps' && steps}
            <span class="inline-flex items-center gap-1 desktop:gap-px tabular-nums" title="Checklist">
              <ListChecks class="size-3" />{steps.done}/{steps.total}
            </span>
          {/if}
          {#if part === 'comments' && task.comment_count > 0}
            <span class="inline-flex items-center gap-1 desktop:gap-px tabular-nums" title="Comments">
              <MessageSquare class="size-3" />{task.comment_count}
            </span>
          {/if}
        {/each}
        {#if listRight}
          <span class="ml-auto inline-flex max-w-36 items-center gap-1 truncate text-xs text-faint" title="List">
            {#if listRight === 'inbox'}
              <span class="truncate">Inbox</span><InboxIcon class="size-3.5 shrink-0" />
            {:else}
              <span class="truncate">{listRight.name}</span>
              <ListGlyph emoji={listRight.emoji} class="[&_span]:text-xs [&_svg]:size-3.5" />
            {/if}
          </span>
        {/if}
      </div>
    {/if}
  </div>
  <TaskRowHoverActions
    {task}
    {isOpen}
    smartLabel={smart.label}
    {list}
    {via}
    {whenOpen}
    {menuOpen}
    onwhen={() => (whenOpen = true)}
    onmenu={openMenu}
    bind:whenButton
    bind:more
  />
</div>
</ListRow>
{#if expanded && countAction === 'inline'}
  <InlineSubtasks parentId={task.id} />
{/if}
{/if}

<Menu bind:open={menuOpen} anchor={menuAnchor} {items} label="Task actions" returnFocus={row} />

<PriorityMenu
  bind:open={priorityOpen}
  anchor={more ?? row}
  current={task.priority}
  returnFocus={row}
  onpick={(p) => void setTaskPriority(task, p)}
/>

<ListPicker
  bind:open={pickerOpen}
  anchor={more ?? row}
  current={task.list_id}
  onpick={(list) => void moveTaskTo(task, list)}
/>

{#if isOpen}
  <WhenHost
    bind:open={whenOpen}
    anchor={whenButton ?? row}
    value={{ date: task.due_date, time: task.due_time, repeat: taskRepeat(task) }}
    exclude={task.id}
    onchange={(next) => void setTaskWhen(task, next.date, next.time, next.repeat ?? null)}
  />
{/if}
