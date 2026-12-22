<!--
  CaptureBox: the one box that adds a Task or edits one in place. "+ New task", Q (inline in the
  view, or floating as Quick add anywhere) and Quick edit all use it, so there is one thing to
  learn. As you type it reads dates, weekdays, times, Repeats, #List and p1-p4 (Rust does the
  reading, see `parseCapture`): the winning word of each kind (the last one typed) is highlighted in
  the text, a solid dark red with white letters, and nothing else says how it was read except the
  property chips (the Date chip shows the day in its tone). Tapping or clicking a highlight keeps
  that word as text: it turns plain, the caret stays where it was, and the earlier word of that kind
  takes over. ⌫ only deletes; the shorter text is read again, and only whole words match. Adding or
  saving sends the typed text with the winning words cut out (`Parsed.title`, Rust does the cutting;
  never the whole text, unless that would leave nothing). Property chips (List, When, Priority, Notes) set the rest
  by hand; a chip you use turns the typed words of its kind into text, so the two never fight.
  # shows matching Lists (↑ ↓ move, Enter or Tab accept: Enter never adds while they show) and an
  unknown #Name offers "New list" and is made when the Task is added. ⇧↵ drops into notes (⌫ on
  empty notes goes back to the title, ⌘↵ adds). A multi-line paste is one Task: the first line is
  the title, the rest its notes.
  On Mac and web the chips are outlined with no chevron, a set one has an × that unsets it, a
  leading grey + opens the same menu as the phone's, and a 28px square accent button sends. There,
  while adding, the Priority chip types "p1" to "p3" into the name (marked like any typed word;
  Priority 4 takes it out), and nothing is sent while the name holds only recognised words.
  `floating` is the Quick add card: one row ("+ · Task name · × · send") while empty, and one-shot.
  Adding (mode "add"): Enter adds and the box stays open for the next one (not `floating`); Esc or clicking away
  closes it, asking first (Add / Discard / Keep editing) when something was typed. Quick edit (mode
  "edit"): the box is pre-filled with the Task; words already in the old title are not read again,
  only new text; Enter saves (with Undo); Esc or clicking away with changes asks Save / Discard /
  Keep editing. `listId` and `date` are what a Task added here inherits.
  The title is a wrapping field (never a line break: Enter adds or saves, pasted breaks become
  spaces). A title over 500 characters is not cut: a "Title limit: 510 / 500" line shows under the
  field and nothing can be added or saved until it is shorter. A host asks "may I leave?" with
  `requestLeave()` (true once saved, discarded or clean); `maxHeight` caps the field, which then scrolls; `saveNow()` is Enter for a host's own Save button; `ontext` reports the title as typed and `onfields` the When read from it; `keys` (Esc and Enter go to a host that saves title and notes together) and `focusOnMount={false}` (a host puts the cursor elsewhere) serve the phone's Edit task view and the desktop modal's one box.
  `docked` is the phone's docked Quick add (QuickAddCard): no checkbox, and the bottom row is a round +
  (a menu: Notes, Time, Repeat), the List, Date and Priority chips (they scroll sideways under the button) and the
  round Add button; `isPickerOpen()` tells the host the Date sheet or the draft question is up.
  On a phone the List, Priority and + choices are PhoneMenus above the card (the keyboard stays up, the
  tapped chip stays lit); Date is the full Date sheet.
  `listLocked` (the desktop Sub-task composer, with `composer` and `parentId`; a stronger border on
  the modal's own surface): the List chip shows `listId`, the parent's, and cannot be used (tooltip "Sub-tasks stay in their parent's List"); #List is left as text.
  At the end of the chip row, × does what Esc does and the round button (↑ add, ✓ save) does what
  Enter does. It is dimmed, not disabled, while the title is empty, so a tap never blurs the title.
-->
<script lang="ts">
  import { createQuery } from '@tanstack/svelte-query';
  import { onMount, tick } from 'svelte';
  import ArrowUp from '~icons/lucide/arrow-up';
  import Calendar from '~icons/lucide/calendar';
  import Check from '~icons/lucide/check';
  import Clock from '~icons/lucide/clock';
  import Flag from '~icons/lucide/flag';
  import Inbox from '~icons/lucide/inbox';
  import Plus from '~icons/lucide/plus';
  import ListPlus from '~icons/lucide/list-plus';
  import Repeat from '~icons/lucide/repeat';
  import StickyNote from '~icons/lucide/sticky-note';
  import X from '~icons/lucide/x';
  import { keyboard } from '../../lib/keyboard.svelte';
  import { useSpellcheck } from '../../lib/settings/spellcheck';
  import type { Parsed, Task } from '../../lib/ipc/bindings';
  import { IpcError } from '../../lib/ipc/unwrap';
  import Chip from '../../lib/ui/Chip.svelte';
  import IconButton from '../../lib/ui/IconButton.svelte';
  import Menu, { type MenuItem } from '../../lib/ui/Menu.svelte';
  import PhoneMenu from '../../lib/ui/PhoneMenu.svelte';
  import PhoneMenuRow from '../../lib/ui/PhoneMenuRow.svelte';
  import Tooltip from '../../lib/ui/Tooltip.svelte';
  import type { WhenValue } from '../../lib/ui/WhenPicker.svelte';
  import AutoTextarea from '../../lib/ui/AutoTextarea.svelte';
  import UnsavedDialog from '../../lib/ui/UnsavedDialog.svelte';
  import { LeaveGuard } from '../../lib/leave-guard.svelte';
  import TaskCheckbox from '../../lib/ui/TaskCheckbox.svelte';
  import { notify, notifyError } from '../../lib/ui/toast';
  import { viewport } from '../../lib/viewport.svelte';
  import { todoClock } from './clock.svelte';
  import { announceTaskAdded, announceWhenChange } from './task-actions';
  import {
    applySuggestion,
    captureLeave,
    type CaptureBase,
    type CaptureHand,
    type CaptureWords,
    type CaretSnapshot,
    caretOf,
    caretUntouchedSinceTap,
    hashQuery,
    ignoreKinds,
    ignoreWord,
    listSuggestions,
    markSegments,
    MAX_TITLE,
    NO_WORDS,
    pasteIntoTitle,
    pasteParts,
    pruneWords,
    resolveFields,
    singleLine,
    spanAt,
    type Suggestion,
    suggestionKey,
    titleLimit,
    tokenOnly,
    typePriority,
    unchangedRanges,
  } from './capture';
  import { dateChip } from './quick-add-card';
  import { floatingExpanded } from './quick-add-float';
  import { landedIn, taskRepeat, WHEN_TONE_TEXT } from './dates';
  import type { WhenPreview } from './task-modal';
  import { todoNav } from './nav.svelte';
  import ListGlyph from './ListGlyph.svelte';
  import ListPicker from './ListPicker.svelte';
  import PriorityMenu from './PriorityMenu.svelte';
  import { todoPrefs } from './prefs.svelte';
  import {
    createList,
    createTask,
    invalidateTodo,
    listsQuery,
    parseCapture,
    quickEdit,
  } from './queries';
  import { PRIORITY_NAMES, quickAddedMessage } from './tasks';
  import { visibleOn } from './views';
  import WhenHost from './WhenHost.svelte';

  interface Props {
    mode?: 'add' | 'edit';
    /** The Task being edited (mode "edit"). */
    task?: Task | null;
    /** The List a Task added here goes to; none is the Inbox. */
    listId?: string | null;
    /** The day a Task added here is due. */
    date?: string | null;
    /** A Task added here is a Sub-task of this Task (and so goes in its List, which hides the List chip). */
    parentId?: string | null;
    /** A Task added here is marked as quick-added (the floating Quick add box). */
    quickAdded?: boolean;
    /** The source a Task added here is marked with, over `quickAdded` (another Module's request). */
    source?: string | null;
    /** What the box starts with when adding (the caret ends up after it). */
    initialText?: string;
    /** What a quick edit starts with instead of the Task's title: a draft kept from last time. */
    startText?: string | null;
    placeholder?: string;
    /** Closes the box: Esc, or clicking away when adding. */
    onclose: (reason: 'escape' | 'away') => void;
    /** A Task was added (the box stays open); `where` names its List, or the Inbox. */
    onadded?: (task: Task, where: string) => void;
    /** The quick edit ended: saved, or nothing to save. */
    onsaved?: () => void;
    /** Set while Esc belongs to something inside (suggestions, notes), for a Sheet around. */
    guard?: { escape: boolean };
    /**
     * Only the title, as the Task sheet edits it: no checkbox, no property chips. The highlights,
     * #List suggestions and the quick edit save stay. `class` then styles the title field.
     */
    titleOnly?: boolean;
    /** The box's frame, or with `titleOnly`, the title field's type. */
    class?: string;
    /** Tallest the title field grows, in px; a longer title scrolls inside it. No cap by default. */
    maxHeight?: number | null;
    /** Told the title as it is typed, for a host that shows Save only when it changed. */
    ontext?: (text: string) => void;
    /** Told the When as it is read, for a host that previews it. */
    onfields?: (when: WhenPreview) => void;
    /** Clicking away asks to leave (the default). Off for a host that has its own way out (the phone's Edit task view). */
    leaveOnBlur?: boolean;
    /**
     * A host with its own way out and its own Save (the phone's Edit task view): Esc and Enter go to
     * it instead of the box asking or saving by itself.
     */
    keys?: { escape: () => void; enter: () => void };
    /** The cursor starts in the title (the default); off when a host puts it elsewhere (the Notes). */
    focusOnMount?: boolean;
    /** The phone's docked Quick add: no checkbox, a round + menu and round Add button in the bottom row. */
    docked?: boolean;
    /**
     * The floating Quick add card on Mac and web: no checkbox or frame of its own, one row while
     * empty, and one-shot (the host closes it after an add).
     */
    floating?: boolean;
    /** The desktop end-of-group composer: a bordered box without the checkbox, Notes chip or dashed rule (D25). */
    composer?: boolean;
    /**
     * The desktop Sub-task composer: the List chip shows `listId` (the parent's) and cannot be used
     * ("Sub-tasks stay in their parent's List"), and #List is not read from the text.
     */
    listLocked?: boolean;
  }
  let {
    mode = 'add',
    task = null,
    listId = null,
    date = null,
    parentId = null,
    quickAdded = false,
    source = null,
    initialText = '',
    startText = null,
    placeholder = 'New task',
    onclose,
    onadded,
    onsaved,
    guard = $bindable({ escape: false }),
    titleOnly = false,
    class: cls = '',
    maxHeight = null,
    ontext,
    onfields,
    leaveOnBlur = true,
    keys,
    focusOnMount = true,
    docked = false,
    floating = false,
    composer = false,
    listLocked = false,
  }: Props = $props();

  const spellcheck = useSpellcheck();
  const editing = $derived(mode === 'edit' && task !== null);
  // The mirror and the field share one type setting, so the highlights line up with the text.
  const fieldType = $derived(titleOnly ? cls : docked ? 'py-0 leading-[26px]' : 'py-[3px] leading-[1.45]');
  const PRIORITY_HUE = ['--danger', '--warning', '--accent'];
  const PRIORITY_TEXT = ['text-danger', 'text-warning', 'text-accent'];
  /** The Mac and web layout: outlined chips, a leading +, a square send. */
  const desktopLook = $derived(!viewport.isPhone && !docked && !titleOnly);

  // --- State -------------------------------------------------------------------------------------
  // svelte-ignore state_referenced_locally -- the box starts from the Task it was opened on
  // svelte-ignore state_referenced_locally -- `initialText` is only where the box starts
  let text = $state(mode === 'edit' && task ? (startText ?? task.title) : initialText);
  let notes = $state('');
  let notesOpen = $state(false);
  let words = $state.raw<CaptureWords>(NO_WORDS);
  let hand = $state.raw<CaptureHand>({});
  let parsed = $state.raw<Parsed | null>(null);
  let parsedFor = $state('');
  let caret = $state(0);
  let suggestIndex = $state(0);
  let dismissedAt = $state<number | null>(null);
  let busy = $state(false);
  let cancelled = false;
  let root = $state<HTMLElement | null>(null);
  let input = $state<HTMLTextAreaElement | null>(null);
  let mirror = $state<HTMLElement | null>(null);
  let notesField = $state<HTMLTextAreaElement | null>(null);
  let listChip = $state<HTMLButtonElement | null>(null);
  let whenChip = $state<HTMLButtonElement | null>(null);
  let priorityChip = $state<HTMLButtonElement | null>(null);
  let listOpen = $state(false);
  let whenOpen = $state(false);
  let priorityOpen = $state(false);
  let plusOpen = $state(false);
  let plusBtn = $state<HTMLButtonElement | null>(null);
  /** The docked card's row of property chips, which scrolls sideways. */
  let chipStrip = $state<HTMLElement | null>(null);
  /** The floating card while it is still one row: no chips yet. */
  const compact = $derived(
    floating && !floatingExpanded({ text, notesOpen, handTouched: Object.keys(hand).length > 0 }),
  );
  /** Frame and indent: the boxes that draw their own checkbox. */
  const bare = $derived(titleOnly || docked || composer || floating);
  const pickerOpen = $derived(listOpen || whenOpen || priorityOpen || plusOpen);
  // Phone menus hang above the whole Quick add card, not over its title.
  const menuOver = $derived(docked ? (root?.closest<HTMLElement>('[role="dialog"]') ?? null) : null);

  /**
   * For a host: the Date sheet or the draft question is up and took the keyboard, so it going away
   * is not the box being left. The phone's menus keep the keyboard, so they do not count.
   */
  export const isPickerOpen = () => whenOpen || leaveGuard.open;

  // Back with a phone menu open reaches only the keyboard: the menu goes with it.
  let keyboardWas = false;
  $effect(() => {
    const open = keyboard.open;
    if (docked && keyboardWas && !open) plusOpen = listOpen = priorityOpen = false;
    keyboardWas = open;
  });
  const plusItems: MenuItem[] = [
    { label: 'Notes', icon: StickyNote, onselect: () => void openNotes() },
    { label: 'Time', icon: Clock, onselect: () => (whenOpen = true) },
    { label: 'Repeat', icon: Repeat, onselect: () => (whenOpen = true) },
  ];

  const sidebar = createQuery(() => listsQuery());
  const lists = $derived((sidebar.data?.lists ?? []).map((e) => e.list));

  const base = $derived<CaptureBase>(
    editing && task
      ? {
          listId: task.list_id,
          date: task.due_date,
          time: task.due_time,
          repeat: taskRepeat(task),
          priority: task.priority,
        }
      : { listId, date, time: null, repeat: null, priority: 4 },
  );
  const fields = $derived(resolveFields(parsed, hand, base));
  const limit = $derived(titleLimit(text));
  $effect(() => ontext?.(text));
  $effect(() => onfields?.({ date: fields.date, time: fields.time, repeat: fields.repeat }));
  /** The Task cannot be added or saved while the title is over the limit. */
  const blocked = $derived(limit.over);

  // --- Reading the text --------------------------------------------------------------------------
  let sequence = 0;
  $effect(() => {
    const typed = text;
    const decided = words;
    const frozen = editing && task ? unchangedRanges(task.title, typed) : [];
    if (!todoPrefs.parseDates || !typed.trim()) {
      parsed = null;
      parsedFor = typed;
      return;
    }
    const mine = ++sequence;
    parseCapture(typed, decided, frozen)
      .then((p) => {
        if (mine !== sequence) return;
        // Decisions about words that are gone from the text are forgotten.
        const all = [...p.spans, ...p.alternatives, ...p.ignored];
        parsed = p;
        parsedFor = typed;
        const kept = pruneWords(decided, all);
        // A Sub-task keeps its parent's List: a typed #List stays plain text.
        const next = listLocked ? ignoreKinds(kept, p, ['list']) : kept;
        words = next.ignored.length === kept.ignored.length ? kept : next;
      })
      .catch(() => {
        if (mine === sequence) parsed = null;
      });
  });

  /** The reading of exactly the text as it is now (waits if the one on screen is behind). */
  async function reading(): Promise<Parsed | null> {
    if (!todoPrefs.parseDates || !text.trim()) return null;
    if (parsedFor === text && parsed) return parsed;
    const frozen = editing && task ? unchangedRanges(task.title, text) : [];
    return parseCapture(text, words, frozen).catch(() => null);
  }

  /** The highlights: the words that won, while the reading is of this very text (never on the wrong letters). */
  const highlights = $derived(
    parsed && parsedFor === text ? parsed.spans.filter((s) => !words.ignored.includes(s.key)) : [],
  );
  const segments = $derived(markSegments(text, highlights));
  /** Mac and web, adding: the chip types its Priority, and a name of typed words alone is not sent. */
  const typesTokens = $derived(desktopLook && !editing && todoPrefs.parseDates);
  const nothingToSend = $derived(!text.trim() || (typesTokens && tokenOnly(text, highlights)));

  // --- #List suggestions -------------------------------------------------------------------------
  const hash = $derived(hashQuery(text, caret));
  const suggestions = $derived<Suggestion[]>(
    hash && todoPrefs.parseDates && !listLocked && dismissedAt !== hash.start ? listSuggestions(hash.query, lists) : [],
  );
  $effect(() => {
    void hash?.query;
    suggestIndex = 0;
  });
  $effect(() => {
    if (hash === null) dismissedAt = null;
  });
  $effect(() => {
    guard.escape = suggestions.length > 0 || notesOpen;
  });

  function accept(s: Suggestion | undefined) {
    if (!s || !hash) return;
    const next = applySuggestion(text, hash, s);
    text = next.text;
    void tick().then(() => {
      input?.focus();
      input?.setSelectionRange(next.caret, next.caret);
      caret = next.caret;
    });
  }

  // --- Chips -------------------------------------------------------------------------------------
  const listName = (id: string | null) =>
    id === null ? 'Inbox' : (lists.find((l) => l.id === id)?.name ?? 'Inbox');
  const chosenList = $derived(lists.find((l) => l.id === fields.listId) ?? null);
  /** The Date chip's label and tone (Today green, Tomorrow amber, the week ahead violet). */
  const dateLook = $derived(dateChip(fields, todoClock.today, todoPrefs.timeFormat));

  // A chip used by hand is a decision: the typed words of its kinds become text, so the two agree.
  function pickList(list: { id: string } | null) {
    hand = { ...hand, listId: list?.id ?? null };
    words = ignoreKinds(words, parsed, ['list']);
  }
  function pickWhen(next: WhenValue) {
    hand = { ...hand, date: next.date, time: next.time, repeat: next.repeat ?? null };
    words = ignoreKinds(words, parsed, ['date', 'time', 'repeat']);
  }
  function pickPriority(p: number) {
    if (typesTokens) return void typeToken(p);
    hand = { ...hand, priority: p };
    words = ignoreKinds(words, parsed, ['prio']);
  }
  /** The Priority goes into the name as a typed word, so the reading (not the chip) holds it. */
  async function typeToken(p: number) {
    const read = await reading();
    const span = read?.spans.find((s) => s.kind === 'prio' && !words.ignored.includes(s.key)) ?? null;
    const next = typePriority(text, span, p);
    const { priority: _, ...rest } = hand;
    hand = rest;
    // Priority 4: no earlier "p2" may take over from the word just removed.
    if (p === 4) words = ignoreKinds(words, read, ['prio']);
    text = next.text;
    await tick();
    input?.setSelectionRange(next.caret, next.caret);
    caret = next.caret;
  }

  /** A chip's ×: the title keeps the cursor, since the × goes away with the value. */
  function unset(clear: () => void) {
    clear();
    input?.focus();
  }

  // Back to the title once a picker closes. The docked card's menus never take focus from it, and
  // focusing after one would only bring back a keyboard that was put away.
  const awayFromTitle = $derived(docked ? whenOpen : pickerOpen);
  let wasOpen = false;
  $effect(() => {
    if (wasOpen && !awayFromTitle)
      void tick().then(() => {
        // The + menu's Notes has put the cursor in the notes: leave it there.
        if (document.activeElement !== notesField) input?.focus();
      });
    wasOpen = awayFromTitle;
  });

  /** A chip half under the strip's edge comes fully into view before its menu or picker is placed. */
  const reveal = (chip: HTMLElement | null) => {
    if (viewport.isPhone) chip?.scrollIntoView({ block: 'nearest', inline: 'nearest' });
  };

  // --- Notes -------------------------------------------------------------------------------------
  async function openNotes() {
    notesOpen = true;
    await tick();
    notesField?.focus();
  }
  function closeNotes() {
    notesOpen = false;
    void tick().then(() => {
      input?.focus();
      input?.setSelectionRange(text.length, text.length);
    });
  }
  function fit(el: HTMLTextAreaElement) {
    el.style.height = 'auto';
    el.style.height = `${el.scrollHeight}px`;
  }
  $effect(() => {
    void notes;
    if (notesField) fit(notesField);
  });

  // --- Adding and saving -------------------------------------------------------------------------
  /** Makes the List a `#Name` asked for, if it is new; returns the List the Task goes to. */
  async function settleList(f: typeof fields): Promise<string | null> {
    if (f.newList === null) return f.listId;
    return (await createList(f.newList)).id;
  }

  /** Adds the Task; true once it is added. */
  async function add(): Promise<boolean> {
    if (!text.trim() || busy || blocked) return false;
    busy = true;
    const typed = text;
    const typedNotes = notes;
    try {
      const p = await reading();
      if (typesTokens && tokenOnly(typed, p?.spans ?? [])) return false;
      // The reading of exactly this text says what the title is: the typed words, the winners cut.
      const title = (p?.title ?? typed).trim();
      const f = resolveFields(p, hand, base);
      const target = await settleList(f);
      const added = await createTask({
        title,
        listId: target,
        date: f.date,
        time: f.time,
        repeat: f.repeat,
        priority: f.priority,
        notes: typedNotes,
        source: source ?? (quickAdded ? 'quick_add' : null),
        parentId,
      });
      if (floating) {
        // One-shot: the card fades out as it stands, and leaving it asks nothing.
        cancelled = true;
      } else {
        // The next Task starts clean; what was typed meanwhile is kept.
        if (text === typed) {
          text = '';
          caret = 0;
        }
        notes = '';
        notesOpen = false;
        words = NO_WORDS;
        hand = {};
        parsed = null;
        if (chipStrip) chipStrip.scrollLeft = 0;
      }
      await invalidateTodo();
      const where = target === null ? 'Inbox' : (f.newList ?? listName(target));
      onadded?.(added, where);
      // A Task the typed words sent elsewhere (a later day, another List) would just vanish from
      // this page: say where it went. The floating box (`onadded`) has its own toast.
      if (!onadded && !viewport.isPhone) announceTaskAdded(added, where);
      else if (!onadded && !visibleOn(todoNav.view, added, todoClock.today)) {
        const list = target === null ? null : where;
        notify(quickAddedMessage(added.title, landedIn(added, list, todoClock.today)));
      }
      if (!floating) {
        await tick();
        input?.focus();
        input?.scrollIntoView({ block: 'nearest' });
      }
      return true;
    } catch (e) {
      notifyError(e instanceof IpcError ? e.message : "Couldn't add the Task");
      return false;
    } finally {
      busy = false;
    }
  }

  /** Saves the edit; true once it is saved (or nothing changed). */
  async function save(): Promise<boolean> {
    if (!task || busy || blocked) return false;
    if (!text.trim()) {
      notifyError('A Task needs a title');
      input?.focus();
      return false;
    }
    busy = true;
    const old = task;
    try {
      const p = await reading();
      const title = (p?.title ?? text).trim();
      const f = resolveFields(p, hand, base);
      const target = await settleList(f);
      const previous = {
        title: old.title,
        understood: null,
        due_date: old.due_date,
        due_time: old.due_time,
        repeat: taskRepeat(old),
        priority: old.priority,
        list_id: old.list_id,
      };
      const next = {
        title,
        understood: null,
        due_date: f.date,
        due_time: f.time,
        repeat: f.repeat,
        priority: f.priority,
        list_id: target,
      };
      if (JSON.stringify(previous) === JSON.stringify(next)) {
        onsaved?.();
        return true;
      }
      announceWhenChange(old, await quickEdit(old.id, next));
      void invalidateTodo();
      onsaved?.();
      return true;
    } catch (e) {
      notifyError(e instanceof IpcError ? e.message : "Couldn't save the Task");
      input?.focus();
      return false;
    } finally {
      busy = false;
    }
  }

  /** For a host whose Task changed under an untouched title. */
  export function setTitle(title: string): void {
    text = title;
  }

  /** For a host's own Save button: does what Enter does; true once saved (or nothing changed). */
  export async function saveNow(): Promise<boolean> {
    return blocked ? false : editing ? save() : add();
  }

  const submit = () => {
    if (!blocked) void (editing ? save() : add());
  };
  /** The round button does what Enter does: with # suggestions showing, it takes the highlighted one. */
  const submitByTap = () => (suggestions.length > 0 ? accept(suggestions[suggestIndex]) : submit());

  // --- Leaving with unsaved text -----------------------------------------------------------------
  const leaveGuard = new LeaveGuard();
  // What the question ended in: the Save of an edit has already closed the box (`onsaved`).
  let outcome: 'done' | 'leave' = 'leave';
  let keepKeyboardDown = false;
  const backToTitle = () => {
    if (!keepKeyboardDown) input?.focus();
  };

  /** 'stay' when the user keeps editing, 'done' when saving ended the edit, else 'leave'. */
  async function askLeave(): Promise<'stay' | 'done' | 'leave'> {
    if (leaveGuard.open) return 'stay';
    const verdict = captureLeave({
      mode: editing ? 'edit' : 'add',
      text,
      notes,
      storedTitle: task?.title ?? null,
      handTouched: Object.keys(hand).length > 0,
    });
    if (verdict === 'close') return 'leave';
    outcome = 'leave';
    // A keyboard that was down stays down: the question hands focus back to what had it.
    keepKeyboardDown = docked && !keyboard.open;
    if (keepKeyboardDown) input?.blur();
    const go = await leaveGuard.ask();
    return go ? outcome : 'stay';
  }
  async function dialogSave() {
    const ok = await (editing ? save() : add());
    outcome = editing ? 'done' : 'leave';
    leaveGuard.answer(ok);
  }
  function dialogDiscard() {
    if (!editing) text = '';
    outcome = 'leave';
    leaveGuard.answer(true);
  }
  function dialogKeep() {
    leaveGuard.answer(false);
    void tick().then(backToTitle);
  }

  /**
   * For a host closing the box from outside (a Sheet's ←, Back): true when it may close, after
   * asking about unsaved text. Saving and discarding have already been done by then.
   */
  export async function requestLeave(): Promise<boolean> {
    return (await askLeave()) !== 'stay';
  }

  async function leave(reason: 'escape' | 'away') {
    const got = await askLeave();
    if (got === 'stay') {
      backToTitle();
      return;
    }
    cancelled = true;
    if (got === 'leave') onclose(reason);
  }
  const cancel = () => void leave('escape');

  // --- Keys, paste, focus ------------------------------------------------------------------------
  function syncCaret() {
    caret = input?.selectionStart ?? 0;
    if (mirror && input) mirror.scrollTop = input.scrollTop;
  }

  /** The title is one line: a break that got in (a drop, a keyboard) becomes a space. */
  function flattenBreaks() {
    if (!input || !/[\r\n]/.test(input.value)) return;
    const at = input.selectionStart ?? 0;
    input.value = singleLine(input.value);
    input.setSelectionRange(at, at);
    text = input.value;
  }

  function oninput() {
    flattenBreaks();
    syncCaret();
  }

  /** Safety net: the caret follows keys the field handles itself. */
  function onkeyup() {
    syncCaret();
  }

  // Tapping a highlight keeps its word as text. The tap moves the caret into the word; the caret
  // must stay where it was, so the selection is recorded as the pointer goes down and put back.
  let pressedAt: CaretSnapshot | null = null;
  function onpointerdown() {
    pressedAt = input ? caretOf(input) : null;
  }
  function onclick() {
    const before = pressedAt;
    pressedAt = null;
    if (!input) return;
    const hit =
      input.selectionStart === input.selectionEnd ? spanAt(highlights, input.selectionStart ?? 0) : null;
    if (!hit || !before) {
      syncCaret();
      return;
    }
    words = ignoreWord(words, hit.key);
    const tapped = caretOf(input);
    const put = () => {
      if (!input || document.activeElement !== input) return;
      // Only while the tap's own state stands: a key typed right after is never pulled back.
      if (!caretUntouchedSinceTap(tapped, caretOf(input))) return;
      input.setSelectionRange(before.start, before.end);
      syncCaret();
    };
    put();
    // A touch keyboard may place its own caret just after the click.
    requestAnimationFrame(put);
  }

  function onkeydown(e: KeyboardEvent) {
    if (e.isComposing) return;
    const key = suggestionKey(e.key, e.shiftKey, {
      count: suggestions.length,
      index: suggestIndex,
    });
    if (key) {
      e.preventDefault();
      e.stopPropagation();
      if (key.type === 'move') suggestIndex = key.index;
      else if (key.type === 'accept') accept(suggestions[suggestIndex]);
      else dismissedAt = hash?.start ?? null;
      return;
    }
    if (e.key === 'Enter') {
      e.preventDefault();
      if (e.shiftKey) {
        if (!editing) void openNotes();
      } else if (keys) keys.enter();
      else submit();
      return;
    }
    if (e.key === 'Escape') {
      e.preventDefault();
      e.stopPropagation();
      if (keys) keys.escape();
      else cancel();
      return;
    }
  }

  function onnoteskeydown(e: KeyboardEvent) {
    if (e.isComposing) return;
    if (e.key === 'Enter' && (e.metaKey || e.ctrlKey)) {
      e.preventDefault();
      submit();
    } else if (e.key === 'Escape' || (e.key === 'Backspace' && notes === '')) {
      e.preventDefault();
      e.stopPropagation();
      closeNotes();
    }
  }

  function onpaste(e: ClipboardEvent) {
    const pasted = e.clipboardData?.getData('text/plain') ?? '';
    if (editing && input) {
      // Quick edit keeps a multi-line paste in the title (Capture sends the rest to the notes).
      const from = input.selectionStart ?? text.length;
      const got = pasteIntoTitle(text, from, input.selectionEnd ?? text.length, pasted);
      if (!got) return;
      e.preventDefault();
      text = got.text;
      void tick().then(() => {
        input?.setSelectionRange(got.caret, got.caret);
        caret = got.caret;
      });
      return;
    }
    const parts = pasteParts(pasted);
    if (!parts || !input) return;
    e.preventDefault();
    const start = input.selectionStart ?? text.length;
    const end = input.selectionEnd ?? text.length;
    text = `${text.slice(0, start)}${parts.title}${text.slice(end)}`;
    if (parts.notes) {
      notes = notes ? `${notes}\n${parts.notes}` : parts.notes;
      notesOpen = true;
    }
  }

  // Clicking away: asks first when there is unsaved text, else closes. The box's own chips keep the focus where
  // it is (see `keepFocus`), and a picker open from it is part of it.
  function onfocusout(e: FocusEvent) {
    const to = e.relatedTarget;
    if (to instanceof Node && root?.contains(to)) return;
    setTimeout(() => {
      if (!leaveOnBlur || cancelled || busy || pickerOpen || !root?.isConnected) return;
      const now = document.activeElement;
      if (now && root.contains(now)) return;
      // The Task sheet is itself the dialog and editor popup, so with `titleOnly` it is not a picker.
      const popups = titleOnly ? '[role="menu"], [role="listbox"]' : '[role="menu"], [role="dialog"], [role="listbox"], [data-editor-popup]';
      if (now?.closest(popups)) return;
      if (leaveGuard.open) return;
      void leave('away');
    }, 0);
  }

  /** Buttons in the box must not take focus from the title: that would count as clicking away. */
  const keepFocus = (e: Event) => e.preventDefault();

  onMount(() => {
    if (!focusOnMount) return;
    // Desktop: at once, so a key typed right after the box opens lands in it. The phone keeps its
    // timing (a tick later only); both focus again a tick later for the caret.
    if (!viewport.isPhone) input?.focus();
    void tick().then(() => {
      input?.focus();
      input?.setSelectionRange(text.length, text.length);
      caret = text.length;
    });
  });
</script>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions -- the group only watches focus leave -->
<div
  bind:this={root}
  role="group"
  aria-label={editing ? 'Quick edit' : 'New task'}
  data-capture-box
  {onfocusout}
  class={titleOnly
    ? 'min-w-0 flex-1'
    : docked
      ? cls
      : floating
        ? cls
        : composer
        ? (listLocked ? 'rounded-sm border border-line-strong bg-pop' : 'rounded-md border border-line bg-surface') + ' px-3 py-2.5 ' + cls
        : 'rounded-md bg-surface px-2.5 py-2 shadow-pop ' + cls}
>
  <div
    class="grid gap-x-2 {titleOnly ? 'items-center' : 'items-start'} {bare
      ? 'grid-cols-[1fr]'
      : 'grid-cols-[26px_1fr] phone:grid-cols-[30px_1fr]'}"
  >
    {#if !bare}
      <span aria-hidden="true" class="pointer-events-none grid h-[calc(1lh+6px)] place-items-center leading-[1.45]">
        <TaskCheckbox checked={false} label="New task" disabled />
      </span>
    {/if}
    <div class="relative min-w-0 {compact ? 'pr-17 pl-9' : ''}">
      <div
        bind:this={mirror}
        aria-hidden="true"
        class="pointer-events-none absolute inset-y-0 {compact ? 'right-17 left-9' : 'inset-x-0'} overflow-hidden whitespace-pre-wrap text-ink [overflow-wrap:anywhere] {maxHeight === null ? '' : '[scrollbar-gutter:stable]'} {fieldType}"
      >
        {#each segments as seg, i (i)}{#if seg.mark}<mark class="rounded-[4px] bg-capture-mark text-on-capture-mark">{seg.text}</mark
            >{:else}{seg.text}{/if}{/each}
      </div>
      <AutoTextarea
        data-bare=""
        bind:ref={input}
        bind:value={text}
        label={editing ? 'Task title' : placeholder}
        {placeholder}
        {maxHeight}
        {...{ autocorrect: 'on' }}
        enterkeyhint={docked ? 'send' : undefined}
        spellcheck={spellcheck.on}
        role="combobox"
        aria-expanded={suggestions.length > 0}
        aria-controls="capture-lists"
        aria-activedescendant={suggestions.length > 0 ? `capture-list-${suggestIndex}` : undefined}
        class="relative [overflow-wrap:anywhere] placeholder:text-faint! {fieldType}"
        style="color: transparent; caret-color: var(--ink)"
        {onkeydown}
        {onpaste}
        {oninput}
        {onkeyup}
        {onpointerdown}
        {onclick}
        onselect={syncCaret}
        onscroll={syncCaret}
      />
    </div>
  </div>

  <div class={bare ? '' : 'ml-8.5 phone:ml-9.5'}>
    <div role="status" aria-live="polite">
      {#if limit.over}
        <p class="pt-1 text-xs text-danger">Title limit: {limit.count} / {MAX_TITLE}</p>
      {/if}
    </div>
    {#if suggestions.length > 0}
      <div
        id="capture-lists"
        role="listbox"
        aria-label="Lists"
        class="my-1 flex w-60 max-w-full flex-col rounded-sm border border-line bg-pop p-1 shadow-pop"
      >
        {#each suggestions as s, i (s.kind === 'list' ? s.id : 'new')}
          <button
            type="button"
            id="capture-list-{i}"
            role="option"
            aria-selected={i === suggestIndex}
            onpointerdown={keepFocus}
            onclick={() => accept(s)}
            class="flex h-8 w-full cursor-pointer items-center gap-2 rounded-sm px-2 text-left text-sm text-ink
              transition-colors duration-(--dur) ease-out hover:bg-hover {i === suggestIndex ? 'bg-hover' : ''}"
          >
            {#if s.kind === 'list'}
              <ListGlyph emoji={s.emoji} />
              <span class="min-w-0 flex-1 truncate">{s.name}</span>
            {:else}
              <ListPlus class="size-4 text-hue-todo" />
              <span class="min-w-0 flex-1 truncate">New list “{s.name}”</span>
            {/if}
          </button>
        {/each}
      </div>
    {/if}

    {#if notesOpen}
      <textarea
        bind:this={notesField}
        bind:value={notes}
        data-bare
        aria-label="Notes"
        placeholder="Notes (Markdown). - [ ] adds a checklist item"
        rows="2"
        onkeydown={onnoteskeydown}
        class="selectable mt-1 block min-h-12 w-full resize-none overflow-hidden border-t border-line bg-transparent pt-1.5 text-[0.9rem]
          leading-[1.5] text-muted outline-none placeholder:text-faint"
      ></textarea>
    {/if}

    {#snippet propertyChips(c: string)}
      <!-- A Sub-task always lives in its parent's List: nothing to choose. -->
      {#if listLocked}
        <Tooltip label="Sub-tasks stay in their parent’s List">
          {#snippet trigger({ props })}
            <Chip
              {...props}
              class="{c} cursor-default! hover:border-line-strong!"
              boxed={desktopLook}
              chevron={false}
              aria-disabled="true"
              aria-label="List: {chosenList?.name ?? 'Inbox'}. Sub-tasks stay in their parent’s List"
              onpointerdown={keepFocus}
            >
              {#if chosenList}
                <ListGlyph emoji={chosenList.emoji} class="[&_span]:text-sm [&_svg]:size-3.5" />
                <span class="max-w-40 truncate">{chosenList.name}</span>
              {:else}
                <Inbox class="size-3.5" />
                Inbox
              {/if}
            </Chip>
          {/snippet}
        </Tooltip>
      {:else if !parentId}
      <Chip
        class={c}
        square={docked}
        boxed={desktopLook}
        onclear={desktopLook && (chosenList || fields.newList) ? () => unset(() => pickList(null)) : undefined}
        clearLabel="Clear List"
        aria-expanded={listOpen}
        bind:ref={listChip}
        tone={chosenList || fields.newList ? 'warm' : 'plain'}
        hue="--hue-todo"
        aria-label="List: {fields.newList ? `new list ${fields.newList}` : (chosenList?.name ?? 'Inbox')}. Choose a List"
        aria-haspopup="dialog"
        onpointerdown={keepFocus}
        onclick={() => {
          reveal(listChip);
          listOpen = true;
        }}
      >
        {#if fields.newList}
          <ListPlus class={docked ? 'size-5' : desktopLook ? 'size-3.5 text-hue-todo' : 'size-3.5'} />
          <span class="max-w-40 truncate">{fields.newList}</span>
        {:else if chosenList}
          <ListGlyph emoji={chosenList.emoji} class={docked ? '[&_span]:text-base [&_svg]:size-5' : '[&_span]:text-sm [&_svg]:size-3.5'} />
          <span class="max-w-40 truncate {desktopLook ? 'text-hue-todo' : ''}">{chosenList.name}</span>
        {:else}
          <Inbox class={docked ? 'size-5' : 'size-3.5'} />
          Inbox
        {/if}
      </Chip>
      {/if}
      <Chip
        class={c}
        square={docked}
        boxed={desktopLook}
        onclear={desktopLook && (fields.date || fields.time)
          ? () => unset(() => pickWhen({ date: null, time: null, repeat: null }))
          : undefined}
        clearLabel="Clear date"
        bind:ref={whenChip}
        tone={fields.date || fields.time ? 'warm' : 'plain'}
        hue="--hue-todo"
        aria-label="When: {dateLook.label}"
        aria-haspopup="dialog"
        onpointerdown={keepFocus}
        onclick={() => {
          reveal(whenChip);
          whenOpen = true;
        }}
      >
        {@const WhenIcon = fields.repeat ? Repeat : Calendar}
        <span class="inline-flex items-center {docked ? 'gap-2' : 'gap-1.5'} {WHEN_TONE_TEXT[dateLook.tone]}">
          <WhenIcon class={docked ? 'size-5' : 'size-3.5'} />{dateLook.label}
        </span>
      </Chip>
      <Chip
        class={c}
        square={docked}
        boxed={desktopLook}
        onclear={desktopLook && fields.priority < 4 ? () => unset(() => pickPriority(4)) : undefined}
        clearLabel="Clear Priority"
        aria-expanded={priorityOpen}
        bind:ref={priorityChip}
        icon={desktopLook ? undefined : Flag}
        tone={fields.priority < 4 ? 'warm' : 'plain'}
        hue={PRIORITY_HUE[fields.priority - 1] ?? '--accent'}
        aria-label="Priority: {PRIORITY_NAMES[fields.priority]}"
        aria-haspopup="menu"
        onpointerdown={keepFocus}
        onclick={() => {
          reveal(priorityChip);
          priorityOpen = true;
        }}
      >
        {#if desktopLook}
          <span class="inline-flex items-center gap-1 {PRIORITY_TEXT[fields.priority - 1] ?? ''}">
            <Flag class="size-3.5" />{fields.priority < 4 ? `P${fields.priority}` : 'Priority'}
          </span>
        {:else}
          {fields.priority < 4 ? `P${fields.priority}` : 'Priority'}
        {/if}
      </Chip>
    {/snippet}
    {#if docked}
      <div class="mt-4 flex items-center gap-2">
        <IconButton
          bind:ref={plusBtn}
          icon={Plus}
          label="More: notes, time, repeat"
          tooltip={false}
          aria-haspopup="menu"
          aria-expanded={plusOpen}
          onpointerdown={keepFocus}
          onclick={() => (plusOpen = !plusOpen)}
          class="size-8! flex-none rounded-sm! bg-active text-ink! hover:bg-active! [&_svg]:size-5"
        />
        <div bind:this={chipStrip} class="flex min-w-0 flex-1 items-center gap-2 overflow-x-auto [scrollbar-width:none] [&::-webkit-scrollbar]:hidden">
          {@render propertyChips('flex-none scroll-mx-1 border-transparent bg-active!')}
        </div>
        <IconButton
          icon={ArrowUp}
          label="Add"
          variant="solid"
          hue="--hue-todo"
          aria-disabled={!text.trim() || busy || blocked}
          class="size-10! flex-none rounded-[11px]! {!text.trim() || busy || blocked ? '[&_svg]:opacity-45' : ''}"
          onpointerdown={keepFocus}
          onclick={submitByTap}
        />
      </div>
    {:else if desktopLook}
      <!-- Empty and floating, the row is pulled up over the title's line: + at its left, × and send at its right. -->
      <div
        class="flex items-center gap-1.5 {compact
          ? 'pointer-events-none relative -mt-7 h-7'
          : composer || floating
            ? 'mt-2'
            : 'mt-1.5 border-t border-dashed border-line pt-1.5'}"
      >
        {#if !editing}
          <IconButton
            bind:ref={plusBtn}
            icon={Plus}
            label="More: notes, time, repeat"
            tooltip={false}
            size="sm"
            aria-haspopup="menu"
            aria-expanded={plusOpen}
            onpointerdown={keepFocus}
            onclick={() => (plusOpen = !plusOpen)}
            class="pointer-events-auto flex-none rounded-[6px]! bg-active text-ink!"
          />
        {/if}
        {#if !compact}
          <div class="flex min-w-0 flex-wrap items-center gap-1.5">{@render propertyChips('')}</div>
        {/if}
        <div class="pointer-events-auto ml-auto flex flex-none items-center gap-1">
          <IconButton
            icon={X}
            label={editing ? 'Cancel' : 'Close'}
            shortcut="Esc"
            variant="quiet"
            size="sm"
            onpointerdown={keepFocus}
            onclick={cancel}
          />
          <IconButton
            icon={editing ? Check : ArrowUp}
            label={editing ? 'Save' : 'Add'}
            shortcut="↵"
            variant="solid"
            size="sm"
            aria-disabled={nothingToSend || busy || blocked}
            class="rounded-[6px]! {nothingToSend || busy || blocked ? 'opacity-50' : ''}"
            onpointerdown={keepFocus}
            onclick={submitByTap}
          />
        </div>
      </div>
    {:else if !titleOnly}
    <div class="flex flex-wrap items-center gap-1.5 mt-1.5 border-t border-dashed border-line pt-1.5">
      {@render propertyChips('')}
      {#if !editing && !notesOpen}
        <Chip icon={StickyNote} aria-label="Add notes" onpointerdown={keepFocus} onclick={() => void openNotes()}>
          Notes
        </Chip>
      {/if}
      <div class="ml-auto flex items-center gap-1">
        <IconButton
          icon={X}
          label={editing ? 'Cancel' : 'Close'}
          shortcut="Esc"
          variant="quiet"
          onpointerdown={keepFocus}
          onclick={cancel}
        />
        <IconButton
          icon={editing ? Check : ArrowUp}
          label={editing ? 'Save' : 'Add'}
          shortcut="↵"
          variant="solid"
          hue="--hue-todo"
          aria-disabled={!text.trim() || busy || blocked}
          class={!text.trim() || busy || blocked ? 'opacity-50' : ''}
          onpointerdown={keepFocus}
          onclick={submitByTap}
        />
      </div>
    </div>
    {/if}
  </div>
</div>

{#if viewport.isPhone}
  <PhoneMenu bind:open={plusOpen} anchor={plusBtn} over={menuOver} label="More" align="start">
    {#each plusItems as item (item.label)}
      <PhoneMenuRow
        onclick={() => {
          plusOpen = false;
          item.onselect();
        }}
      >
        {#if item.icon}<item.icon class="size-5 shrink-0 text-muted" />{/if}
        <span>{item.label}</span>
      </PhoneMenuRow>
    {/each}
  </PhoneMenu>
{:else}
  <Menu bind:open={plusOpen} anchor={plusBtn} items={plusItems} label="More" side={floating ? 'bottom' : 'top'} />
{/if}

<ListPicker
  bind:open={listOpen}
  anchor={listChip}
  current={fields.listId}
  title="List"
  phoneMenu
  over={menuOver}
  onpick={pickList}
/>
<PriorityMenu
  bind:open={priorityOpen}
  anchor={priorityChip}
  current={fields.priority}
  returnFocus={null}
  phoneMenu
  over={menuOver}
  onpick={pickPriority}
/>
<WhenHost
  bind:open={whenOpen}
  anchor={compact ? plusBtn : whenChip}
  value={{ date: fields.date, time: fields.time, repeat: fields.repeat }}
  exclude={editing && task ? task.id : null}
  onchange={pickWhen}
/>

<UnsavedDialog
  todo
  open={leaveGuard.open}
  overSheet
  title={editing ? 'Save changes?' : 'Add this task?'}
  body={editing ? "You changed this Task and haven't saved it." : "This Task hasn't been added yet."}
  saveLabel={editing ? 'Save' : 'Add'}
  cancelLabel="Keep editing"
  saveDisabled={blocked || (typesTokens && tokenOnly(text, highlights))}
  onsave={() => void dialogSave()}
  ondiscard={dialogDiscard}
  oncancel={dialogKeep}
/>
