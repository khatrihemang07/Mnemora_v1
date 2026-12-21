<!--
  TaskSheetBody: one Task, open for reading and editing. From the top: the diamond and the title
  (a CaptureBox quick edit: words are read as you type; Enter or leaving saves), the chips List ·
  When · Priority, the notes in the live Markdown editor (in the app Font), Comments
  with a composer, a History fold (latest line and "Show all"), and a footer with "Created … · Done …"
  and the ⋯ menu (this is the desktop layout; the phone has its own, below). Everything autosaves: title and notes 600 ms after the last keystroke, as one
  editing session per opening, and when the sheet closes. ⌘↑ / ⌘↓ switch to the previous or next Task
  of the list behind it, ⌘↵ and Esc close (so does Enter in the notes on desktop; Shift+Enter is a new line). A failed save keeps the text and says so.
  The title is the exception to autosave: clicking it opens a CaptureBox that saves with Save or Enter, and
  leaving with changes asks. On a desktop the box sits in place with a border and Cancel / Save under it.

  On a phone the sheet is a stack of rounded cards (header row: List › and ⋯; title; Notes cut to four lines;
  When; Priority once set; chips for what is unset; a folding Comments row that opens the Comments sheet; ⋯ opens the
  TaskMenuSheet, with Created, History and the Repeat actions), with the compact bar (`bar()`,
  for Sheet's `cap`) and the pinned "Add a comment" box (`addComment()`, for its `footer`) drawn by TaskSheet.
  The title or the notes open the full-screen "Edit task" view (← · Edit task · Save; the title card, then
  the Notes filling the space above the keyboard) with the cursor where it was tapped. Title and notes save
  together with Save (notes do not autosave there); ←, Android Back, Esc and closing the sheet ask Save /
  Discard / Keep editing when either changed (`editDecision`, exact: nothing typed just leaves).
-->
<script lang="ts">
  import { createQuery } from '@tanstack/svelte-query';
  import { useOwnerAttachments } from '../../lib/attachments/load';
  import { onDestroy, onMount, tick, untrack } from 'svelte';
  import ArrowLeft from '~icons/lucide/arrow-left';
  import Calendar from '~icons/lucide/calendar';
  import AlignLeft from '~icons/lucide/align-left';
  import ChevronRight from '~icons/lucide/chevron-right';
  import CircleX from '~icons/lucide/circle-x';
  import Ellipsis from '~icons/lucide/ellipsis';
  import Flag from '~icons/lucide/flag';
  import FolderInput from '~icons/lucide/folder-input';
  import Inbox from '~icons/lucide/inbox';
  import Repeat from '~icons/lucide/repeat';
  import StickyNote from '~icons/lucide/sticky-note';
  import SkipForward from '~icons/lucide/skip-forward';
  import Trash2 from '~icons/lucide/trash-2';
  import X from '~icons/lucide/x';
  import type { Task } from '../../lib/ipc/bindings';
  import { queryClient } from '../../lib/ipc/query-client';
  import { IpcError } from '../../lib/ipc/unwrap';
  import { keyboard } from '../../lib/keyboard.svelte';
  import { interceptBack } from '../../lib/router/back-button.svelte';
  import { LeaveGuard } from '../../lib/leave-guard.svelte';
  import { setTimer } from '../../lib/timing';
  import { viewport } from '../../lib/viewport.svelte';
  import { cssPx } from '../../lib/ui/css-px';
  import { toggleTaskLine } from '../../lib/ui/markdown/tasks';
  import UnsavedDialog from '../../lib/ui/UnsavedDialog.svelte';
  import { formatHm } from '../../lib/ui/when-time';
  import Button from '../../lib/ui/Button.svelte';
  import Chip from '../../lib/ui/Chip.svelte';
  import ErrorBanner from '../../lib/ui/ErrorBanner.svelte';
  import IconButton from '../../lib/ui/IconButton.svelte';
  import MarkdownInline from '../../lib/ui/MarkdownInline.svelte';
  import { useSpellcheck } from '../../lib/settings/spellcheck';
  import MarkdownEditor from '../../lib/ui/MarkdownEditor.svelte';
  import Menu, { type MenuItem } from '../../lib/ui/Menu.svelte';
  import Skeleton from '../../lib/ui/Skeleton.svelte';
  import TaskCheckbox from '../../lib/ui/TaskCheckbox.svelte';
  import { notify, notifyError } from '../../lib/ui/toast';
  import { todoClock } from './clock.svelte';
  import { plainTitle } from './notes';
  import { titleMaxHeight, titleSavable } from './capture';
  import CaptureBox from './CaptureBox.svelte';
  import CommentsSection from './CommentsSection.svelte';
  import CommentsSheet from './CommentsSheet.svelte';
  import SubtasksSection from './SubtasksSection.svelte';
  import TaskCommentsFold from './TaskCommentsFold.svelte';
  import NotesFiles from './NotesFiles.svelte';
  import TaskNotesCard from './TaskNotesCard.svelte';
  import { createdStamp, isOverdue, stampLabel, taskRepeat, WHEN_TONE_TEXT, whenChipLabel, whenLook } from './dates';
  import HistorySection from './HistorySection.svelte';
  import { taskLink } from './deep-link';
  import TaskMenuSheet from './TaskMenuSheet.svelte';
  import ListGlyph from './ListGlyph.svelte';
  import ListPicker from './ListPicker.svelte';
  import { todoNav } from './nav.svelte';
  import { listView, smartView } from './views';
  import { nextDue } from '../../lib/ui/when-repeat';
  import PriorityMenu from './PriorityMenu.svelte';
  import { todoPrefs } from './prefs.svelte';
  import {
    invalidateTodo,
    listsQuery,
    taskQuery,
    todoKeys,
    updateTask,
  } from './queries';
  import {
    deleteTaskWithUndo,
    moveTaskTo,
    setTaskPriority,
    setTaskWhen,
    skipRepeating,
    tickTask,
    untickTask,
    wontDoTask,
  } from './task-actions';
  import { taskFocus } from './task-focus.svelte';
  import { editingHold } from '../../lib/editing-hold';
  import { TaskEditing } from './task-editing';
  import { type CommentsMode, editDecision } from './task-edit-view';
  import { IDLE_KEYS, reduceKey } from './task-keymap';
  import { inSheetScope } from './task-keys.svelte';
  import { remoteDeletes } from './remote-delete';
  import { taskSheet } from './task-sheet.svelte';
  import { nextText } from './dates';
  import { priorityTone, PRIORITY_NAMES } from './tasks';
  import WhenHost from './WhenHost.svelte';

  /** `setFull` asks the sheet around to open fully (the phone's Edit task view) or go back to part. */
  let { id, setFull }: { id: string; setFull?: (full: boolean) => void } = $props();

  const query = createQuery(() => taskQuery(id));
  const noteFiles = useOwnerAttachments(() => ({ kind: 'task_notes', id }));
  const sidebar = createQuery(() => listsQuery());
  const stored = $derived(query.data);
  const list = $derived(
    stored?.list_id ? (sidebar.data?.lists.find((e) => e.list.id === stored.list_id)?.list ?? null) : null,
  );

  // --- Editing: one session per opening of the sheet -----------------------------------------
  let editing = $state.raw<TaskEditing<Task> | null>(null);
  // The field being typed in waits for changes from other devices (Rust merges them when we let
  // go); the sheet's other fields refresh as they arrive. `title` also covers the recognised words.
  const hold = editingHold('todo_task', untrack(() => id));
  /** Lets go of a field once what was typed is saved. */
  const letGo = async (scope: 'title' | 'notes') => {
    await editing?.flush();
    await hold.release(scope);
  };
  let title = $state('');
  let notes = $state('');
  let saveError = $state<unknown>(null);
  /** The newest `updated_at` this sheet has seen: later ones came from elsewhere (a completion). */
  let knownAt = 0;
  /** The title is shown with its inline Markdown until it is clicked; then CaptureBox edits it. */
  let titleEditing = $state(false);
  const titleLook = 'min-w-0 flex-1 pt-0.5 font-content text-[1.12rem] leading-[1.35] font-(weight:--display-weight)';
  /** The phone's title: `text-xl` in the content font. */
  const phoneTitleLook = 'min-w-0 flex-1 font-content text-xl leading-[1.3] font-(weight:--display-weight)';

  let box = $state<ReturnType<typeof CaptureBox> | null>(null);
  /** The title as typed in the box, for Save to know whether anything changed. */
  let draft = $state('');
  /** The phone's Edit task view: where the cursor starts while it is open, else null (on a desktop the title edits in place). */
  let phoneEdit = $state<'title' | 'notes' | null>(null);
  const editView = $derived(phoneEdit !== null && viewport.isPhone);
  /** The notes as typed in the Edit task view (they save with Save, not on a pause). */
  let notesDraft = $state('');
  /** The Edit task view's verdict on the title and notes against the stored ones. */
  const edit = $derived(stored ? editDecision({ title: draft, notes: notesDraft }, stored) : null);
  const savable = $derived(
    editView ? (edit?.savable ?? false) : stored ? titleSavable(draft, stored.title) : false,
  );

  async function editTitle() {
    if (viewport.isPhone) return openEdit('title');
    // Notes typed just before are saved first, so the title box starts with nothing pending.
    await editing?.flush();
    void hold.take('title');
    titleEditing = true;
    setFull?.(true);
  }

  /** Opens the phone's Edit task view with the cursor in the title or the notes. */
  async function openEdit(focus: 'title' | 'notes') {
    // Anything pending (a ticked checklist box) is saved first; if that fails the view stays closed.
    if (editing?.unsaved && !(await editing.flush())) {
      notifyError("Couldn't save your changes. Try again.");
      return;
    }
    const t = stored;
    if (!t) return;
    void hold.take('title');
    void hold.take('notes');
    // Exactly what is stored (and so what was just saved): no trimming, so leaving without typing is never "changed".
    draft = t.title;
    notesDraft = notes;
    phoneEdit = focus;
    setFull?.(true);
    if (focus === 'notes') void tick().then(() => editor?.focus());
  }

  /** The title box is done (saved or closed): the sheet shows the stored title from now on, at part height. */
  function endTitleEdit() {
    const phoneView = phoneEdit !== null;
    titleEditing = false;
    phoneEdit = null;
    setFull?.(false);
    void letGo('title');
    if (phoneView) void letGo('notes');
    // Focus goes back to the title, not to the checkbox (where Enter would complete the Task). A touch screen has no use for it.
    if (!viewport.isPhone) void tick().then(() => titleDisplay?.focus({ preventScroll: true }));
    // The sheet was being closed by a click on its scrim: saving or discarding finishes that.
    if (scrimClose) {
      scrimClose = false;
      taskSheet.close();
    }
  }
  let titleDisplay = $state<HTMLElement | null>(null);
  /** The last pointer press was on the sheet's scrim (set while editing, read when the edit ends). */
  let scrimClose = false;
  function noteScrimPress(e: PointerEvent) {
    scrimClose =
      titleEditing && e.target instanceof Element && e.target.matches('.bg-scrim[data-editor-popup]');
  }

  // The phone's Save / Discard / Keep editing question (the desktop box asks for itself).
  const leaveGuard = new LeaveGuard();
  let outcome: 'done' | 'leave' = 'leave';
  /** 'stay' when the user keeps editing, 'done' when saving ended the edit, else 'leave'. */
  async function askLeave(): Promise<'stay' | 'done' | 'leave'> {
    if (!edit?.dirty) return 'leave';
    if (leaveGuard.open) return 'stay';
    outcome = 'leave';
    const go = await leaveGuard.ask();
    return go ? outcome : 'stay';
  }
  async function dialogSave() {
    const ok = await saveEdit();
    outcome = 'done';
    leaveGuard.answer(ok);
  }
  const dialogDiscard = () => {
    outcome = 'leave';
    leaveGuard.answer(true);
  };
  const dialogKeep = () => leaveGuard.answer(false);

  /** ←, Back, Esc and Cancel: leaves the edit, asking first when something changed. */
  async function leaveEdit() {
    if (editView) {
      if ((await askLeave()) === 'leave') endTitleEdit();
      return;
    }
    if ((await box?.requestLeave()) ?? true) endTitleEdit();
  }
  /**
   * Save: on a desktop what Enter does in the title box (it ends the edit itself once saved). On a
   * phone the notes go first (one save), then the title through the box; true once both are saved.
   */
  async function saveEdit(): Promise<boolean> {
    if (!editView) return (await box?.saveNow()) ?? false;
    const e = edit;
    if (!e?.savable) return false;
    if (e.notesChanged) {
      editing?.setNotes(notesDraft);
      if (!(await editing?.flush())) {
        notifyError("Couldn't save the notes");
        return false;
      }
      notes = notesDraft;
    }
    if (!e.titleChanged) {
      endTitleEdit();
      return true;
    }
    return (await box?.saveNow()) ?? false;
  }
  /** For the sheet around, before it closes: true when it may. */
  export async function requestLeave(): Promise<boolean> {
    if (editView) return (await askLeave()) !== 'stay';
    if (!titleEditing) return true;
    return (await box?.requestLeave()) ?? true;
  }
  /** For the sheet around, on Esc: on a phone the Edit task view takes it (returns true). */
  export function escapeEdit(): boolean {
    if (!editView) return false;
    void leaveEdit();
    return true;
  }
  /** Closes the sheet, after asking about a title being edited. */
  async function closeSheet() {
    if (await requestLeave()) taskSheet.close();
  }

  /** A Sub-task's header names its parent: the crumb after the List opens the parent's own sheet. */
  const parentCrumb = $derived(
    stored?.parent_id && stored.parent_title !== null
      ? { id: stored.parent_id, title: plainTitle(stored.parent_title) }
      : null,
  );
  async function openParent() {
    if (!parentCrumb || !(await requestLeave())) return;
    taskSheet.open(parentCrumb.id);
  }

  /** The List chip: closes the sheet and shows that List (the Inbox for a loose Task), with ← back. */
  async function openList() {
    if (!(await requestLeave())) return;
    taskSheet.close();
    todoNav.openFromHere(list ? listView(list.id) : smartView('inbox'));
  }

  // Android Back leaves the Edit task view instead of closing the sheet.
  $effect(() => {
    if (!editView) return;
    return interceptBack(() => void leaveEdit());
  });

  // The title box fills the space between the top bar and the Notes, above the keyboard; the Notes keep at least NOTES_MIN.
  const NOTES_MIN = 120;
  /** The title card's padding and border (p-4), and the wrapper's pt-2 above it. */
  const TITLE_CARD_PAD = 42;
  let headerH = $state(0);
  let viewTick = $state(0);
  let titleMax = $state<number | null>(null);
  let sheetRoot = $state<HTMLElement | null>(null);
  $effect(() => {
    if (!editView) return;
    const bump = () => (viewTick += 1);
    const vv = window.visualViewport;
    window.addEventListener('resize', bump);
    vv?.addEventListener('resize', bump);
    return () => {
      window.removeEventListener('resize', bump);
      vv?.removeEventListener('resize', bump);
    };
  });
  $effect(() => {
    if (!editView) {
      titleMax = null;
      return;
    }
    void viewTick;
    const lift = keyboard.open ? keyboard.inset : 0;
    void draft;
    const sheetH = cssPx('calc(100dvh - env(safe-area-inset-top))') - lift;
    // What the sheet spends besides the three rows: its padding and gaps (read from the page), the
    // bottom safe area when no keyboard covers it, and the "Title limit" line when it shows.
    const cs = sheetRoot ? getComputedStyle(sheetRoot) : null;
    const pad = cs ? parseFloat(cs.paddingTop) + parseFloat(cs.paddingBottom) : 38;
    const gaps = cs ? 2 * parseFloat(cs.rowGap || '12') : 24;
    const safe = lift > 0 ? 0 : cssPx('env(safe-area-inset-bottom)');
    const status = sheetRoot?.querySelector<HTMLElement>('[data-capture-box] [role="status"]')?.offsetHeight ?? 0;
    titleMax = titleMaxHeight({
      sheetH,
      header: headerH,
      notes: NOTES_MIN,
      spacing: pad + gaps + safe + status + TITLE_CARD_PAD,
    });
  });
  const spellcheck = useSpellcheck();
  let editor = $state<ReturnType<typeof MarkdownEditor> | null>(null);

  function begin(t: Task) {
    knownAt = t.updated_at;
    title = t.title;
    notes = t.notes;
    editing = new TaskEditing<Task>(
      {
        update: updateTask,
        setTimer,
        onSaved: (saved) => {
          saveError = null;
          knownAt = Math.max(knownAt, saved.updated_at);
          queryClient.setQueryData(todoKeys.task(id), saved);
          void invalidateTodo();
        },
        onError: (e) => {
          saveError = e;
        },
      },
      t.id,
      { title: t.title, notes: t.notes },
      crypto.randomUUID(),
    );
  }

  $effect(() => {
    const t = stored;
    if (!t) return;
    untrack(() => {
      if (!editing) begin(t);
      // Text changed elsewhere (completing a repeating Task resets its Checklist) is taken as
      // stored, unless there is typing waiting to be saved.
      else if (t.updated_at > knownAt && !editing.unsaved) {
        knownAt = t.updated_at;
        editing.adopt(t);
        title = t.title;
        notes = t.notes;
      }
    });
  });

  // The keys 1 to 4 and ⇧Space act on this Task while the sheet is open.
  $effect(() => {
    taskSheet.task = stored ?? null;
    return () => {
      taskSheet.task = null;
    };
  });

  // A Task that is gone (deleted elsewhere, a stale link): say so and close.
  $effect(() => {
    if (!deleting && query.isError && query.error instanceof IpcError && query.error.code === 'not_found') {
      // Sync already told the person (with Restore) when another device deleted it.
      if (remoteDeletes.has(id)) remoteDeletes.clear(id);
      else notifyError('That Task no longer exists');
      taskSheet.close();
    }
  });

  onMount(() => {
    const leaving = () => void editing?.flush();
    const hidden = () => document.visibilityState === 'hidden' && leaving();
    document.addEventListener('visibilitychange', hidden);
    window.addEventListener('pagehide', leaving);
    window.addEventListener('beforeunload', leaving);
    return () => {
      document.removeEventListener('visibilitychange', hidden);
      window.removeEventListener('pagehide', leaving);
      window.removeEventListener('beforeunload', leaving);
    };
  });
  onDestroy(() => void (editing?.flush() ?? Promise.resolve()).then(() => hold.releaseAll()));

  /** The Task as the sheet shows it: stored fields, with the text being edited. */
  const current = $derived<Task | null>(
    stored ? { ...stored, title: title.trim() || stored.title, notes } : null,
  );
  const isOpen = $derived(stored?.state === 'open');
  const overdue = $derived(stored ? isOverdue(stored, todoClock.today) : false);
  const repeat = $derived(stored ? taskRepeat(stored) : null);
  const skipTo = $derived(
    repeat && stored?.due_date ? nextDue(repeat, stored.due_date, todoClock.today) : null,
  );

  async function toggleDone() {
    const t = current;
    if (!t) return;
    await editing?.flush();
    if (t.state === 'open') await tickTask(t);
    else await untickTask(t);
  }

  let deleting = false;

  async function remove() {
    const t = current;
    if (!t) return;
    deleting = true;
    await editing?.flush();
    taskSheet.close();
    void deleteTaskWithUndo(t);
  }

  // --- Chips and menu ---------------------------------------------------------------------------
  let listChip = $state<HTMLButtonElement | null>(null);
  let whenChip = $state<HTMLButtonElement | null>(null);
  let priorityChip = $state<HTMLButtonElement | null>(null);
  let moreButton = $state<HTMLButtonElement | null>(null);
  /** The phone's ⋯ menu sheet (from the header's ⋯ and the compact bar's). */
  let phoneMenuOpen = $state(false);
  let commentsMode = $state<CommentsMode>('folded');
  /** The phone's Comments sheet, and whether it opens with the cursor in the composer. */
  let commentsOpen = $state(false);
  let commentsFocus = $state(false);
  let commentsSection = $state<ReturnType<typeof CommentsSection> | null>(null);

  // 💬 / C: once the Task has loaded, the cursor goes to the Comment box (the phone's Comments sheet there).
  $effect(() => {
    if (!taskSheet.wantsComment || !stored) return;
    taskSheet.wantsComment = false;
    if (viewport.isPhone) openComments(true);
    // A frame later, so the Dialog's own opening focus does not take it back.
    else void tick().then(() => requestAnimationFrame(() => commentsSection?.focusComposer()));
  });
  // Opened or stepped by the keyboard: the title takes a visible focus (not when 💬 / C wants the Comment box).
  $effect(() => {
    if (!taskSheet.focusTitle || !stored || !titleDisplay) return;
    taskSheet.focusTitle = false;
    if (viewport.isPhone) return;
    // A frame later, so the Sheet's own opening focus on its panel does not take it back.
    void tick().then(() => requestAnimationFrame(() => titleDisplay?.focus({ preventScroll: true })));
  });
  /** The title card has scrolled off the top: the compact bar shows. */
  let titleGone = $state(false);
  let titleSentinel = $state<HTMLElement | null>(null);
  let listOpen = $state(false);
  let whenOpen = $state(false);
  let priorityOpen = $state(false);
  let menuOpen = $state(false);

  const items = $derived<MenuItem[]>([
    ...(parentCrumb
      ? []
      : [
          {
            label: 'Move to…',
            icon: FolderInput,
            // The menu is closing as this runs; open the picker once it has let go of focus.
            onselect: () => queueMicrotask(() => (listOpen = true)),
          },
        ]),
    ...(skipTo
      ? [
          {
            label: `Skip to ${nextText(skipTo, todoClock.today)}`,
            icon: SkipForward,
            shortcut: '⇧Space',
            onselect: () => current && void skipRepeating(current),
          },
        ]
      : isOpen
        ? [
            {
              label: 'Won’t do',
              icon: CircleX,
              shortcut: '⇧Space',
              onselect: () => current && void wontDoTask(current),
            },
          ]
        : []),
    {
      label: 'Delete',
      icon: Trash2,
      danger: true,
      separatorBefore: true,
      onselect: () => void remove(),
    },
  ]);

  // --- The phone's compact bar and pinned comment box, drawn by TaskSheet through Sheet's slots -------
  /** What the compact bar shows, or null while the Task has not loaded. */
  export function bar() {
    if (!stored || !viewport.isPhone || editView) return null;
    return {
      shown: titleGone,
      title: plainTitle(title),
      checked: !isOpen,
      wont: stored.state === 'wont',
      tone: checkboxTone,
      label: isOpen ? 'Complete this Task' : 'Reopen this Task',
      onchange: () => void toggleDone(),
      onmore: () => (phoneMenuOpen = true),
    };
  }
  /** The pinned "Add a comment" box: opens the Comments sheet with the cursor in the composer. */
  export function addComment() {
    openComments(true);
  }
  function openComments(focus: boolean) {
    commentsFocus = focus;
    commentsOpen = true;
  }

  /** "Copy link to task": the link goes on the clipboard. */
  async function copyLink() {
    try {
      await navigator.clipboard.writeText(taskLink(id));
      notify('Link copied');
    } catch {
      notifyError("Couldn't copy the link");
    }
  }

  // The compact bar fades in once the title card has scrolled under the top edge (a sentinel under the card).
  $effect(() => {
    const sentinel = titleSentinel;
    const root = sentinel?.closest('[data-sheet-scroll]');
    if (!sentinel || !root) {
      titleGone = false;
      return;
    }
    const barH = 52;
    const io = new IntersectionObserver(
      (entries) => {
        const e = entries[entries.length - 1];
        titleGone = !!e && !e.isIntersecting && e.boundingClientRect.bottom <= (e.rootBounds?.top ?? 0) + 1;
      },
      { root, rootMargin: `-${barH}px 0px 0px 0px` },
    );
    io.observe(sentinel);
    return () => {
      io.disconnect();
      titleGone = false;
    };
  });

  /** A checklist box ticked in the phone's Notes card: saved as the notes always are, after a pause. */
  function tickNote(line: number) {
    const next = toggleTaskLine(notes, line);
    if (next === null) return;
    void hold.take('notes');
    notes = next;
    editing?.setNotes(next);
    // Saved now, then let go, so notes from other devices keep merging.
    void letGo('notes');
  }

  // --- Keys: ⌘↑ ⌘↓ move through the list behind the sheet, ⌘↵ closes -----------------------------
  /** The Tasks in the list behind the sheet, as they were when it opened. */
  let order: string[] = [];
  const domOrder = () => taskFocus.ids();

  function step(delta: number) {
    if (!order.includes(id)) order = domOrder();
    const at = order.indexOf(id);
    const next = at === -1 ? undefined : order[at + delta];
    if (next) taskSheet.switchTo(next);
  }

  onMount(() => {
    order = domOrder();
  });

  /** The sheet owns ⌘↑ ⌘↓ ⌘↵ even from inside its editor, so it listens before the editor does. */
  function onkeydown(e: KeyboardEvent) {
    if (!inSheetScope(e.target)) return;
    // The title box keeps its own ⌘↵ (it saves first); closing or switching now would drop the title.
    if (e.target instanceof Element && e.target.closest('[data-capture-box]')) return;
    const { action } = reduceKey(
      IDLE_KEYS,
      e,
      { typing: false, overlay: false, sheet: true, target: 'ring', taskOpen: false, onControl: false, subtask: false },
      0,
    );
    if (action?.type === 'sheet-step') step(action.dir);
    else if (action?.type === 'sheet-close') void closeSheet();
    else return;
    e.preventDefault();
    e.stopPropagation();
  }

  const footerDone = $derived(
    stored?.closed_at != null && stored.state !== 'open'
      ? `${stored.state === 'wont' ? 'Won’t do' : 'Done'} ${stampLabel(stored.closed_at, todoClock.today, todoPrefs.timeFormat)}`
      : null,
  );
  const PRIORITY_HUE = ['--danger', '--warning', '--accent'];
  const PRIORITY_TEXT = ['text-danger', 'text-warning', 'text-accent'];
  const checkboxTone = $derived<'plain' | 'p1' | 'p2' | 'p3' | 'overdue'>(
    stored && isOpen && stored.priority < 4 ? priorityTone(stored.priority) : overdue ? 'overdue' : 'plain',
  );
  /** The phone's When row: Today green, Tomorrow amber, the week violet, further out plain, overdue red. */
  const whenRow = $derived.by(() => {
    const look = whenLook(stored?.due_date ?? null, todoClock.today);
    // Only an open Task is Overdue; a closed one's old date is just a date.
    return !isOpen && look.tone === 'overdue' ? { ...look, tone: 'far' as const } : look;
  });
  /** Buttons beside the title box must not take its focus: that would count as clicking away. */
  const keepFocus = (e: Event) => e.preventDefault();
</script>

<svelte:window onkeydowncapture={onkeydown} onpointerdowncapture={noteScrimPress} />

<!-- The title saves through CaptureBox's quick edit, so its highlights apply here too. -->
{#snippet titleBox()}
  {#if stored}
    {#if viewport.isPhone}
      <CaptureBox
        bind:this={box}
        mode="edit"
        titleOnly
        task={stored}
        maxHeight={titleMax}
        leaveOnBlur={false}
        focusOnMount={phoneEdit === 'title'}
        keys={{ escape: () => void leaveEdit(), enter: () => void saveEdit() }}
        ontext={(t) => (draft = t)}
        class="{phoneTitleLook} {isOpen ? '' : 'text-muted'}"
        onsaved={endTitleEdit}
        onclose={endTitleEdit}
      />
    {:else}
      <div class="flex min-w-0 flex-1 flex-col gap-2">
        <div class="rounded-md border border-line-strong bg-surface px-2.5 py-1.5 focus-within:border-accent">
          <CaptureBox
            bind:this={box}
            mode="edit"
            titleOnly
            task={stored}
            ontext={(t) => (draft = t)}
            class="{titleLook} {isOpen ? '' : 'text-muted'}"
            onsaved={endTitleEdit}
            onclose={endTitleEdit}
          />
        </div>
        <div class="flex justify-end gap-2">
          <Button size="sm" variant="ghost" onmousedown={keepFocus} onclick={() => void leaveEdit()}>Cancel</Button>
          <Button size="sm" variant="primary" disabled={!savable} onmousedown={keepFocus} onclick={() => void saveEdit()}>Save</Button>
        </div>
      </div>
    {/if}
  {/if}
{/snippet}

<!-- The desktop's Notes editor (autosaves on a pause). -->
{#snippet notesBlock()}
  <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -- a bigger target for the editor; it has its own keyboard handling -->
  <div
    class="cursor-text border-t border-line pt-2.5 [--md-cb-hue:var(--hue-todo)]"
    onclick={(e) => e.target === e.currentTarget && editor?.focus()}
  >
    <NotesFiles taskId={id}>
      <MarkdownEditor
        bind:this={editor}
        spellcheck={spellcheck.on}
        value={notes}
        onchange={(text) => {
          hold.take('notes');
          notes = text;
          editing?.setNotes(text);
        }}
        onfocuschange={(focused) => {
          if (!focused) void letGo('notes');
        }}
        onfinish={() => void closeSheet()}
        label="Notes"
        placeholder="Notes (Markdown). - [ ] adds a checklist item"
        bare
        checklist
        class="min-h-20 text-[0.95rem] leading-[1.6]"
      />
    </NotesFiles>
  </div>
{/snippet}

<!--
  The phone's Edit task view: the notes fill the space above the keyboard and save with Save. One
  editor stays mounted while the cursor moves between the title and the notes, and a tap on the card
  moves focus without ever dropping it to the page (which would hide and re-show the keyboard).
-->
{#snippet editNotes()}
  <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -- a bigger target for the editor; it has its own keyboard handling -->
  <div
    class="relative min-h-0 flex-1 cursor-text overflow-y-auto rounded-md border border-line bg-surface-2 py-3.5 pr-4 pl-13 shadow-card [--md-cb-hue:var(--hue-todo)]"
    onpointerdown={(e) => {
      // Not on the editor itself: move focus there now, before the page could take it.
      if (e.target instanceof Element && !e.target.closest('.cm-editor')) {
        e.preventDefault();
        editor?.focus();
      }
    }}
  >
    <AlignLeft class="absolute top-[1.1rem] left-4 size-5 text-muted" />
    <NotesFiles taskId={id}>
      <MarkdownEditor
        bind:this={editor}
        spellcheck={spellcheck.on}
        value={notesDraft}
        onchange={(text) => (notesDraft = text)}
        onescape={() => void leaveEdit()}
        onfinish={() => void saveEdit()}
        ownScrollBox
        label="Notes"
        placeholder="Notes (Markdown). - [ ] adds a checklist item"
        bare
        checklist
        class="min-h-20 font-content text-md leading-[1.55]"
      />
    </NotesFiles>
  </div>
{/snippet}

{#snippet phoneCheckbox()}
  {#if stored}
    <TaskCheckbox
      checked={!isOpen}
      wont={stored.state === 'wont'}
      label={isOpen ? 'Complete this Task' : 'Reopen this Task'}
      tone={checkboxTone}
      onchange={() => void toggleDone()}
      class="mt-px"
    />
  {/if}
{/snippet}

{#if query.isPending || !stored || !editing}
  <div bind:this={sheetRoot} data-task-sheet class="flex flex-col gap-3 bg-pop px-4 pt-3 pb-3.5 phone:min-h-[64dvh] phone:px-3.5 phone:pt-6">
    {#if query.isError}
      <ErrorBanner message="The Task couldn't load." error={query.error} onretry={() => query.refetch()} />
    {:else}
      <div class="flex flex-col gap-3 py-2">
        <Skeleton class="h-6 w-64" />
        <Skeleton class="h-5 w-40" />
        <Skeleton class="h-20 w-full" />
      </div>
    {/if}
  </div>
{:else if editView}
  <!-- Edit task: every layer carries the sheet's surface, so nothing can show through while the keyboard moves. -->
  <div bind:this={sheetRoot} data-task-sheet class="flex h-full flex-col gap-0.5 bg-pop pb-2">
    <div bind:clientHeight={headerH} class="flex min-h-13 flex-none items-center gap-1 border-b border-line bg-pop pr-2 pl-1">
      <IconButton icon={ArrowLeft} label="Back" class="size-11" onclick={() => void leaveEdit()} />
      <span class="flex-1 pl-2 text-md font-medium text-ink">Edit task</span>
      <Button
        variant="ghost"
        size="lg"
        disabled={!savable}
        class={savable ? 'text-hue-todo!' : 'text-faint!'}
        onmousedown={keepFocus}
        onclick={() => void saveEdit()}
      >
        Save
      </Button>
    </div>
    <div class="flex min-h-0 flex-1 flex-col gap-0.5 bg-pop px-2 pt-2">
      <div class="flex flex-none items-start gap-3 rounded-md border border-line bg-surface-2 p-4 shadow-card">
        {@render phoneCheckbox()}
        {@render titleBox()}
      </div>
      {@render editNotes()}
    </div>
  </div>
{:else if viewport.isPhone}
  <div bind:this={sheetRoot} data-task-sheet class="flex min-h-[64dvh] flex-col gap-0.5 bg-pop px-2 pt-5 pb-2">
    <div class="flex min-h-13 items-center justify-between pr-0.5 pl-1">
      <div class="flex min-w-0 items-center">
      <button
        bind:this={listChip}
        type="button"
        aria-label="List: {list?.name ?? 'Inbox'}. Open this list"
        onclick={() => void openList()}
        class="flex min-h-11 min-w-0 cursor-pointer items-center gap-3.5 rounded-md px-2.5 text-md font-medium text-ink transition-colors duration-(--dur) ease-out active:bg-active"
      >
        {#if list}<ListGlyph emoji={list.emoji} class="[&_span]:text-lg [&_svg]:size-5" />{:else}<Inbox class="size-5 shrink-0 text-muted" />{/if}
        <span class="truncate font-content">{list?.name ?? 'Inbox'}</span>
        <ChevronRight class="size-4 shrink-0 text-muted" />
      </button>
      {#if parentCrumb}
        <button
          type="button"
          aria-label="Parent task: {parentCrumb.title}. Open it"
          onclick={() => void openParent()}
          class="-ml-1.5 flex min-h-11 min-w-0 cursor-pointer items-center gap-3.5 rounded-md px-2.5 text-md font-medium text-ink transition-colors duration-(--dur) ease-out active:bg-active"
        >
          <span class="truncate font-content">{parentCrumb.title}</span>
          <ChevronRight class="size-4 shrink-0 text-muted" />
        </button>
      {/if}
      </div>
      <IconButton
        icon={Ellipsis}
        label="Task actions"
        class="size-11"
        onclick={() => (phoneMenuOpen = true)}
      />
    </div>

    <div class="flex items-start gap-3 rounded-md border border-line bg-surface-2 p-4 shadow-card">
      {@render phoneCheckbox()}
      <!-- svelte-ignore a11y_click_events_have_key_events -- Enter and Space are handled below -->
      <div
        bind:this={titleDisplay}
        role="button"
        tabindex="0"
        aria-label="Title: {plainTitle(title)}. Edit"
        class="{phoneTitleLook} cursor-text [overflow-wrap:anywhere] {isOpen ? '' : 'text-muted'}"
        onclick={(e) => !(e.target as Element).closest('a') && void editTitle()}
        onkeydown={(e) => {
          if (e.key === 'Enter' || e.key === ' ') {
            e.preventDefault();
            void editTitle();
          }
        }}
      >
        <MarkdownInline source={title} />
      </div>
    </div>
    <i bind:this={titleSentinel} aria-hidden="true" class="-mt-px block h-px"></i>

    {#if notes.trim() !== '' || (noteFiles.data?.length ?? 0) > 0}
      <TaskNotesCard taskId={stored.id} {notes} ontoggle={(line) => tickNote(line)} onedit={() => void openEdit('notes')} />
    {/if}

    <button
      bind:this={whenChip}
      type="button"
      disabled={!isOpen}
      aria-label="When: {whenChipLabel(stored, todoClock.today, todoPrefs.timeFormat)}"
      aria-haspopup="dialog"
      onclick={() => (whenOpen = true)}
      class="flex min-h-13 w-full cursor-pointer items-center gap-4 rounded-md border border-line bg-surface-2 px-4 text-left text-md text-ink shadow-card
        transition-colors duration-(--dur) ease-out active:bg-active disabled:cursor-default disabled:opacity-60"
    >
      <Calendar class="size-5 shrink-0 {WHEN_TONE_TEXT[whenRow.tone]}" />
      <span class="font-content {whenRow.tone === 'overdue' ? 'text-danger' : whenRow.tone === 'none' ? 'text-muted' : ''}">{whenRow.label}</span>
      {#if stored.due_time}<span class="text-sm text-muted tabular-nums">{formatHm(stored.due_time, todoPrefs.timeFormat)}</span>{/if}
      {#if repeat}<Repeat class="size-4 shrink-0 text-muted" aria-label="Repeats" />{/if}
    </button>

    {#if stored.priority < 4}
      <button
        bind:this={priorityChip}
        type="button"
        disabled={!isOpen}
        aria-label="Priority: {PRIORITY_NAMES[stored.priority]}"
        aria-haspopup="dialog"
        onclick={() => (priorityOpen = true)}
        class="flex min-h-13 w-full cursor-pointer items-center gap-4 rounded-md border border-line bg-surface-2 px-4 text-left text-md text-ink shadow-card
          transition-colors duration-(--dur) ease-out active:bg-active disabled:cursor-default disabled:opacity-60"
      >
        <!-- Lucide sets fill="none" on the path itself, so the fill must target the path. -->
        <Flag class="size-5 shrink-0 [&_path]:[fill:currentColor] {PRIORITY_TEXT[stored.priority - 1] ?? ''}" />
        <span class="font-content">{PRIORITY_NAMES[stored.priority]}</span>
      </button>
    {/if}

    {#if notes.trim() === '' || stored.priority === 4}
      <div class="rounded-md border border-line bg-surface-2 py-2 pl-2 shadow-card">
        <div class="flex gap-2 overflow-x-auto pr-2 [scrollbar-width:none] [&::-webkit-scrollbar]:hidden">
          {#if notes.trim() === ''}
            <button
              type="button"
              onclick={() => void openEdit('notes')}
              class="flex min-h-11 flex-none cursor-pointer items-center gap-2 rounded-md bg-active px-4 text-base text-ink"
            >
              <StickyNote class="size-4 text-muted" />Notes
            </button>
          {/if}
          {#if stored.priority === 4}
            <button
              bind:this={priorityChip}
              type="button"
              disabled={!isOpen}
              aria-haspopup="dialog"
              onclick={() => (priorityOpen = true)}
              class="flex min-h-11 flex-none cursor-pointer items-center gap-2 rounded-md bg-active px-4 text-base text-ink disabled:cursor-default disabled:opacity-60"
            >
              <Flag class="size-4 text-muted" />Priority
            </button>
          {/if}
        </div>
      </div>
    {/if}

    {#if saveError !== null}
      <ErrorBanner
        error={saveError}
        message="Couldn't save this Task. Your text is safe here."
        onretry={() => void editing?.flush()}
      />
    {/if}

    <SubtasksSection parent={stored} />

    <TaskCommentsFold taskId={id} bind:mode={commentsMode} onopen={openComments} />
  </div>
{:else}
  <div bind:this={sheetRoot} data-task-sheet class="flex flex-col gap-3 px-4 pt-3 pb-3.5">
    {#if parentCrumb}
      <nav aria-label="Breadcrumb" class="-mb-1.5 flex min-w-0 items-center gap-0.5 text-xs text-muted">
        <button
          type="button"
          onclick={() => void openList()}
          class="max-w-40 cursor-pointer truncate rounded-sm px-1 hover:text-ink"
        >
          {list?.name ?? 'Inbox'}
        </button>
        <ChevronRight class="size-3 shrink-0" />
        <button
          type="button"
          aria-label="Parent task: {parentCrumb.title}. Open it"
          onclick={() => void openParent()}
          class="min-w-0 cursor-pointer truncate rounded-sm px-1 hover:text-ink"
        >
          {parentCrumb.title}
        </button>
        <ChevronRight class="size-3 shrink-0" />
      </nav>
    {/if}
    <div class="flex items-start gap-2.5">
      <TaskCheckbox
        checked={!isOpen}
        wont={stored.state === 'wont'}
        label={isOpen ? 'Complete this Task' : 'Reopen this Task'}
        tone={isOpen && stored.priority < 4 ? priorityTone(stored.priority) : overdue ? 'overdue' : 'plain'}
        onchange={() => void toggleDone()}
        class="mt-0.5"
      />
      {#if titleEditing}
        {@render titleBox()}
      {:else}
        <!-- svelte-ignore a11y_click_events_have_key_events -- Enter and Space are handled below -->
        <div
          bind:this={titleDisplay}
          role="button"
          tabindex="0"
          aria-label="Title: {plainTitle(title)}. Edit"
          class="{titleLook} cursor-text [overflow-wrap:anywhere] {isOpen ? '' : 'text-muted'}"
          onclick={(e) => !(e.target as Element).closest('a') && void editTitle()}
          onkeydown={(e) => {
            if (e.key === 'Enter' || e.key === ' ') {
              e.preventDefault();
              void editTitle();
            }
          }}
        >
          <MarkdownInline source={title} />
        </div>
      {/if}
      <IconButton icon={X} label="Close" size="sm" onclick={() => void closeSheet()} class="-mr-1 phone:-my-2 phone:size-11" />
    </div>

    <div class="flex flex-wrap gap-1.5">
      <Chip
        bind:ref={listChip}
        aria-label="List: {list?.name ?? 'Inbox'}. Open this list"
        onclick={() => void openList()}
      >
        {#if list}<ListGlyph emoji={list.emoji} class="[&_span]:text-sm [&_svg]:size-3.5" />{:else}<Inbox class="size-3.5" />{/if}
        <span class="max-w-40 truncate">{list?.name ?? 'Inbox'}</span>
      </Chip>
      <Chip
        bind:ref={whenChip}
        tone={stored.due_date ? 'warm' : 'plain'}
        hue={overdue ? '--danger' : '--hue-todo'}
        disabled={!isOpen}
        aria-label="When: {whenChipLabel(stored, todoClock.today, todoPrefs.timeFormat)}"
        aria-haspopup="dialog"
        onclick={() => (whenOpen = true)}
      >
        {whenChipLabel(stored, todoClock.today, todoPrefs.timeFormat)}
      </Chip>
      <Chip
        bind:ref={priorityChip}
        icon={Flag}
        tone={stored.priority < 4 ? 'warm' : 'plain'}
        hue={PRIORITY_HUE[stored.priority - 1] ?? '--accent'}
        disabled={!isOpen}
        aria-label="Priority: {PRIORITY_NAMES[stored.priority]}"
        aria-haspopup="menu"
        onclick={() => (priorityOpen = true)}
      >
        {stored.priority < 4 ? `P${stored.priority}` : 'Priority'}
      </Chip>
    </div>

    {@render notesBlock()}
    {#if saveError !== null}
      <ErrorBanner
        error={saveError}
        message="Couldn't save this Task. Your text is safe here."
        onretry={() => void editing?.flush()}
      />
    {/if}

    <div class="flex flex-col gap-3.5 border-t border-line pt-2.5">
      <SubtasksSection parent={stored} />
      <CommentsSection bind:this={commentsSection} taskId={id} />
      <HistorySection taskId={id} />
    </div>

    <div class="flex items-center gap-2.5 border-t border-line pt-2 text-[0.72rem] text-faint phone:mt-auto">
      <span>
        Created {stampLabel(stored.created_at, todoClock.today, todoPrefs.timeFormat, false)}{#if footerDone}{' · '}{footerDone}{/if}
      </span>
      <span class="flex-1"></span>
      <IconButton bind:ref={moreButton} icon={Ellipsis} label="Task actions" size="sm" onclick={() => (menuOpen = true)} />
    </div>
  </div>
{/if}

{#if stored && current}
  <UnsavedDialog
    todo
    open={leaveGuard.open}
    overSheet
    title="Save changes?"
    body="You changed this Task and haven't saved it."
    cancelLabel="Keep editing"
    saveDisabled={!savable}
    onsave={() => void dialogSave()}
    ondiscard={dialogDiscard}
    oncancel={dialogKeep}
  />
  {#if viewport.isPhone}
    <TaskMenuSheet
      open={phoneMenuOpen}
      taskId={id}
      created={createdStamp(stored.created_at, todoClock.today, todoPrefs.timeFormat)}
      done={footerDone}
      {isOpen}
      repeating={repeat !== null}
      skipTo={skipTo ? nextText(skipTo, todoClock.today) : null}
      onclose={() => (phoneMenuOpen = false)}
      onedit={() => void openEdit('title')}
      onmove={() => queueMicrotask(() => (listOpen = true))}
      subtask={parentCrumb !== null}
      oncompleteone={() => void toggleDone()}
      onskip={() => void skipRepeating(current)}
      onstop={() => void setTaskWhen(current, stored.due_date, stored.due_time, null)}
      onwont={() => void wontDoTask(current)}
      oncopy={() => void copyLink()}
      ondelete={() => void remove()}
    />
    <CommentsSheet
      open={commentsOpen}
      taskId={id}
      taskTitle={plainTitle(title)}
      focus={commentsFocus}
      onclose={() => (commentsOpen = false)}
    />
  {:else}
    <Menu bind:open={menuOpen} anchor={moreButton} {items} label="Task actions" side="top" />
  {/if}
  <ListPicker
    bind:open={listOpen}
    anchor={viewport.isPhone ? listChip : moreButton}
    current={stored.list_id}
    onpick={(picked) => void moveTaskTo(current, picked)}
  />
  <PriorityMenu
    bind:open={priorityOpen}
    anchor={priorityChip}
    current={stored.priority}
    returnFocus={priorityChip}
    onpick={(p) => void setTaskPriority(current, p)}
  />
  {#if isOpen}
    <WhenHost
      bind:open={whenOpen}
      anchor={whenChip}
      value={{ date: stored.due_date, time: stored.due_time, repeat }}
      exclude={stored.id}
      onchange={(next) => void setTaskWhen(current, next.date, next.time, next.repeat ?? null)}
    />
  {/if}
{/if}
