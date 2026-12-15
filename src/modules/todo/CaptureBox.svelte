<!--
  CaptureBox: the one box that adds a Task or edits one in place. "+ New task", Q (inline in the
  view, or floating as Quick add anywhere) and Quick edit all use it, so there is one thing to
  learn. As you type it reads dates, weekdays, times, Repeats, #List and p1-p4 (Rust does the
  reading, see `parseCapture`): recognised words are highlighted in the text, and "word → meaning"
  chips below say how each was read. × on a chip, or ⌫ right after the word (when the last edit was
  typing), keeps it as text, and a "kept as text ↺" chip reads it again. Every further ⌫ in a row
  deletes, and the shrinking word stays plain until you type or move the caret away; a faint "use
  instead" chip swaps in an earlier word that lost to a later one of the same kind. Property chips (List, When, Priority, Notes) set the rest
  by hand; a chip you use turns the typed words of its kind into text, so the two never fight.
  # shows matching Lists (↑ ↓ move, Enter or Tab accept: Enter never adds while they show) and an
  unknown #Name offers "New list" and is made when the Task is added. ⇧↵ drops into notes (⌫ on
  empty notes goes back to the title, ⌘↵ adds). A multi-line paste is one Task: the first line is
  the title, the rest its notes. The titles keep the typed words.
  Adding (mode "add"): Enter adds and the box stays open for the next one; Esc or clicking away
  closes it, asking first (Add / Discard / Keep editing) when something was typed. Quick edit (mode
  "edit"): the box is pre-filled with the Task; words already in the old title are not read again,
  only new text; Enter saves (with Undo); Esc or clicking away with changes asks Save / Discard /
  Keep editing. `listId` and `date` are what a Task added here inherits.
  The title is a wrapping field (never a line break: Enter adds or saves, pasted breaks become
  spaces). A title over 500 characters is not cut: a "Title limit: 510 / 500" line shows under the
  field and nothing can be added or saved until it is shorter. A host asks "may I leave?" with
  `requestLeave()` (true once saved, discarded or clean); `maxHeight` caps the field, which then scrolls; `saveNow()` is Enter for a host's own Save button; `ontext` reports the title as typed; `keys` (Esc and Enter go to a host that saves title and notes together) and `focusOnMount={false}` (a host puts the cursor elsewhere) serve the phone's Edit task view.
  `docked` is the phone's docked Quick add (QuickAddCard): no checkbox, and the bottom row is a round +
  (a menu: Notes, Time, Repeat), the List, Date and Priority chips (they scroll sideways under the button) and the
  round Add button; `isPickerOpen()` tells the host the Date sheet or the draft question is up.
  On a phone the List, Priority and + choices are PhoneMenus above the card (the keyboard stays up, the
  tapped chip stays lit); Date is the full Date sheet.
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
  import List from '~icons/lucide/list';
  import Plus from '~icons/lucide/plus';
  import ListPlus from '~icons/lucide/list-plus';
  import Repeat from '~icons/lucide/repeat';
  import StickyNote from '~icons/lucide/sticky-note';
  import Undo2 from '~icons/lucide/undo-2';
  import X from '~icons/lucide/x';
  import { keyboard } from '../../lib/keyboard.svelte';
  import { useSpellcheck } from '../../lib/settings/spellcheck';
  import type { Parsed, ParseSpan, Task } from '../../lib/ipc/bindings';
  import { IpcError } from '../../lib/ipc/unwrap';
  import Chip from '../../lib/ui/Chip.svelte';
  import IconButton from '../../lib/ui/IconButton.svelte';
  import Menu, { type MenuItem } from '../../lib/ui/Menu.svelte';
  import PhoneMenu from '../../lib/ui/PhoneMenu.svelte';
  import PhoneMenuRow from '../../lib/ui/PhoneMenuRow.svelte';
  import type { WhenValue } from '../../lib/ui/WhenPicker.svelte';
  import AutoTextarea from '../../lib/ui/AutoTextarea.svelte';
  import UnsavedDialog from '../../lib/ui/UnsavedDialog.svelte';
  import { LeaveGuard } from '../../lib/leave-guard.svelte';
  import TaskCheckbox from '../../lib/ui/TaskCheckbox.svelte';
  import { notify, notifyError } from '../../lib/ui/toast';
  import { viewport } from '../../lib/viewport.svelte';
  import { todoClock } from './clock.svelte';
  import {
    applySuggestion,
    captureLeave,
    carryStreak,
    type DeleteStreak,
    type CaptureBase,
    type CaptureHand,
    type CaptureWords,
    hashQuery,
    ignoreKinds,
    isBackspaceEdit,
    ignoreWord,
    listSuggestions,
    markSegments,
    MAX_TITLE,
    NO_WORDS,
    pasteIntoTitle,
    pasteParts,
    preferWord,
    pressBackspace,
    pruneWords,
    recogniseAgain,
    resolveFields,
    singleLine,
    type Suggestion,
    suggestionKey,
    titleLimit,
    unchangedRanges,
  } from './capture';
  import { dateChipLabel } from './quick-add-card';
  import { landedIn, taskRepeat, whenChipLabel } from './dates';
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
  import {
    mergeUnderstood,
    parseUnderstood,
    serializeUnderstood,
    spanMeaning,
    understoodFromSpans,
    type UnderstoodKind,
  } from './understood';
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
    /** A Task added here is marked as quick-added (the floating Quick add box). */
    quickAdded?: boolean;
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
     * Only the title, as the Task sheet edits it: no checkbox, no property chips. The word chips,
     * #List suggestions and the quick edit save stay. `class` then styles the title field.
     */
    titleOnly?: boolean;
    /** The box's frame, or with `titleOnly`, the title field's type. */
    class?: string;
    /** Tallest the title field grows, in px; a longer title scrolls inside it. No cap by default. */
    maxHeight?: number | null;
    /** Told the title as it is typed, for a host that shows Save only when it changed. */
    ontext?: (text: string) => void;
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
  }
  let {
    mode = 'add',
    task = null,
    listId = null,
    date = null,
    quickAdded = false,
    placeholder = 'New task',
    onclose,
    onadded,
    onsaved,
    guard = $bindable({ escape: false }),
    titleOnly = false,
    class: cls = '',
    maxHeight = null,
    ontext,
    leaveOnBlur = true,
    keys,
    focusOnMount = true,
    docked = false,
  }: Props = $props();

  const spellcheck = useSpellcheck();
  const editing = $derived(mode === 'edit' && task !== null);
  // The mirror and the field share one type setting, so the highlights line up with the text.
  const fieldType = $derived(titleOnly ? cls : docked ? 'py-0 leading-[26px]' : 'py-[3px] leading-[1.45]');
  const PRIORITY_HUE = ['--danger', '--warning', '--accent'];
  const KIND_ICON = { date: Calendar, time: Clock, repeat: Repeat, list: List, prio: Flag } as const;
  const warmChip =
    'bg-[color-mix(in_oklch,var(--hue-todo)_14%,transparent)] text-hue-todo';

  // --- State -------------------------------------------------------------------------------------
  // svelte-ignore state_referenced_locally -- the box starts from the Task it was opened on
  let text = $state(mode === 'edit' && task ? task.title : '');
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
  // A run of ⌫ (see `pressBackspace`): null while the last edit was typing or a caret move.
  let streak: DeleteStreak | null = null;
  // Where the caret was left by the run's last deletion; a different caret ends the run.
  let streakCaret = 0;
  // A deletion is on its way (beforeinput seen, input not yet): its caret move is not the user's.
  let deleting = false;
  // A keyboard that composes words (Android) edits by composition, which cannot be cancelled.
  let composing: { text: string; start: number; end: number; spans: ParseSpan[] } | null = null;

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
        // A word kept as text by ⌫ shrinks into a new key: keep it as text, and read again.
        const carried = carryStreak(decided, streak, all);
        if (carried !== decided) {
          words = carried;
          return;
        }
        parsed = p;
        parsedFor = typed;
        words = pruneWords(decided, all);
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

  const meaningCx = $derived({ today: todoClock.today, timeFormat: todoPrefs.timeFormat });
  const mark = (s: ParseSpan) => spanMeaning(s, meaningCx);
  // The spans are offsets into the text they were read from (`parsedFor`), which may lag the typing.
  const word = (s: ParseSpan) => parsedFor.slice(s.start, s.end);

  // Highlight only while the reading is of this very text, so it never sits on the wrong letters.
  const segments = $derived(
    parsed && parsedFor === text ? markSegments(text, parsed.spans) : [{ text, mark: false }],
  );

  // --- #List suggestions -------------------------------------------------------------------------
  const hash = $derived(hashQuery(text, caret));
  const suggestions = $derived<Suggestion[]>(
    hash && todoPrefs.parseDates && dismissedAt !== hash.start ? listSuggestions(hash.query, lists) : [],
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
    streak = null;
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
  const whenLabel = $derived(
    whenChipLabel(
      {
        due_date: fields.date,
        due_time: fields.time,
        repeat_freq: fields.repeat?.freq ?? null,
        repeat_every: fields.repeat?.every ?? null,
        repeat_days: fields.repeat?.days ?? null,
        repeat_mode: fields.repeat?.mode ?? null,
      },
      todoClock.today,
      todoPrefs.timeFormat,
    ),
  );

  function keepAsText(key: string) {
    words = ignoreWord(words, key);
    input?.focus();
  }
  function readAgain(key: string) {
    // Reading a word again also ends a run of ⌫, which would keep it as text on the next parse.
    streak = null;
    words = recogniseAgain(words, key);
    input?.focus();
  }
  function useInstead(span: ParseSpan) {
    words = preferWord(words, span);
    input?.focus();
  }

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
    hand = { ...hand, priority: p };
    words = ignoreKinds(words, parsed, ['prio']);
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

  /** The record of what the typed words meant, with a List by its id. */
  function record(p: Parsed | null, settled: string | null) {
    return understoodFromSpans(p?.spans ?? [], (s) => (s.kind === 'list' ? settled : s.value));
  }

  /** Adds the Task; true once it is added. */
  async function add(): Promise<boolean> {
    const title = text.trim();
    if (!title || busy || blocked) return false;
    busy = true;
    const typed = text;
    const typedNotes = notes;
    try {
      const p = await reading();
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
        understood: serializeUnderstood(record(p, target)),
        source: quickAdded ? 'quick_add' : null,
      });
      // The next Task starts clean; what was typed meanwhile is kept.
      if (text === typed) {
        text = '';
        caret = 0;
      }
      notes = '';
      notesOpen = false;
      words = NO_WORDS;
      streak = null;
      hand = {};
      parsed = null;
      if (chipStrip) chipStrip.scrollLeft = 0;
      await invalidateTodo();
      const where = target === null ? 'Inbox' : (f.newList ?? listName(target));
      onadded?.(added, where);
      // A Task the typed words sent elsewhere (a later day, another List) would just vanish from
      // this page: say where it went. The floating box (`onadded`) has its own toast.
      if (!onadded && !visibleOn(todoNav.view, added, todoClock.today)) {
        const list = target === null ? null : where;
        notify(quickAddedMessage(added.title, landedIn(added, list, todoClock.today)));
      }
      await tick();
      input?.focus();
      input?.scrollIntoView({ block: 'nearest' });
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
    const title = text.trim();
    if (!title) {
      notifyError('A Task needs a title');
      input?.focus();
      return false;
    }
    busy = true;
    const old = task;
    try {
      const p = await reading();
      const f = resolveFields(p, hand, base);
      const target = await settleList(f);
      const after = {
        due_date: f.date,
        due_time: f.time,
        repeat_freq: f.repeat?.freq ?? null,
        repeat_every: f.repeat?.every ?? null,
        repeat_days: f.repeat?.days ?? null,
        repeat_mode: f.repeat?.mode ?? null,
        priority: f.priority,
        list_id: target,
      };
      const understood = serializeUnderstood(
        mergeUnderstood(parseUnderstood(old.understood), record(p, target), title, after),
      );
      const previous = {
        title: old.title,
        understood: old.understood,
        due_date: old.due_date,
        due_time: old.due_time,
        repeat: taskRepeat(old),
        priority: old.priority,
        list_id: old.list_id,
      };
      const next = {
        title,
        understood,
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
      await quickEdit(old.id, next);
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
    // Moving the caret out of the place the last ⌫ left it ends the run.
    if (streak && !deleting && (input?.selectionStart !== streakCaret || input?.selectionEnd !== streakCaret)) {
      streak = null;
    }
    if (mirror && input) mirror.scrollTop = input.scrollTop;
  }

  /** ⌫ is read from `beforeinput`, which also fires for a phone keyboard that sends no key. */
  function onbeforeinput(e: InputEvent) {
    if (!input) return;
    const snapshot = {
      text,
      start: input.selectionStart ?? 0,
      end: input.selectionEnd ?? 0,
      spans: parsed && parsedFor === text ? parsed.spans : [],
    };
    composing = null;
    deleting = false;
    if (/^delete.*Backward$/.test(e.inputType)) {
      // Nothing to delete (caret at the start): not an edit, so nothing changes.
      if (snapshot.start === 0 && snapshot.end === 0) return;
      deleting = true;
      if (e.inputType === 'deleteContentBackward') {
        const r = pressBackspace(
          { words, streak },
          {
            text: snapshot.text,
            selectionStart: snapshot.start,
            selectionEnd: snapshot.end,
            spans: snapshot.spans,
          },
        );
        words = r.words;
        streak = r.streak;
        if (!r.deletes && e.cancelable) {
          e.preventDefault();
          deleting = false;
          streakCaret = snapshot.start;
        }
        // A deletion that cannot be cancelled still keeps the word as text: it shrinks plain.
      } else {
        // Word and line deletions go on the run too; they un-recognise nothing.
        streak ??= { word: null };
      }
    } else if (e.inputType === 'insertCompositionText' || e.inputType === 'deleteCompositionText') {
      composing = snapshot;
    } else {
      streak = null;
    }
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
    if (composing) {
      // The keyboard edits the word it is composing: one character gone right before the caret is
      // a ⌫; a shorter suggestion swapped in, or anything else, is typing.
      const before = composing;
      composing = null;
      const now = input?.value ?? '';
      if (before.start === before.end && isBackspaceEdit(before.text, before.start, now)) {
        const r = pressBackspace(
          { words, streak },
          {
            text: before.text,
            selectionStart: before.start,
            selectionEnd: before.end,
            spans: before.spans,
          },
        );
        words = r.words;
        streak = r.streak;
        deleting = true;
      } else streak = null;
    }
    if (deleting || streak) streakCaret = input?.selectionStart ?? 0;
    deleting = false;
    syncCaret();
  }

  /** Safety net: no deletion is on its way once a key is released. */
  function onkeyup() {
    deleting = false;
    syncCaret();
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
      streak = null;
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
    streak = null;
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
    void tick().then(() => {
      input?.focus();
      input?.setSelectionRange(text.length, text.length);
      caret = text.length;
    });
  });

  const chipBase = 'inline-flex items-center gap-1 rounded-full py-0.5 text-xs';
</script>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions -- the group only watches focus leave -->
<div
  bind:this={root}
  role="group"
  aria-label={editing ? 'Quick edit' : 'New task'}
  data-capture-box
  {onfocusout}
  class={titleOnly ? 'min-w-0 flex-1' : docked ? cls : 'rounded-md bg-surface px-2.5 py-2 shadow-pop ' + cls}
>
  <div
    class="grid gap-x-2 {titleOnly ? 'items-center' : 'items-start'} {titleOnly || docked
      ? 'grid-cols-[1fr]'
      : 'grid-cols-[26px_1fr] phone:grid-cols-[30px_1fr]'}"
  >
    {#if !titleOnly && !docked}
      <span aria-hidden="true" class="pointer-events-none grid h-[calc(1lh+6px)] place-items-center leading-[1.45]">
        <TaskCheckbox checked={false} label="New task" disabled />
      </span>
    {/if}
    <div class="relative min-w-0">
      <div
        bind:this={mirror}
        aria-hidden="true"
        class="pointer-events-none absolute inset-0 overflow-hidden whitespace-pre-wrap text-transparent [overflow-wrap:anywhere] {maxHeight === null ? '' : '[scrollbar-gutter:stable]'} {fieldType}"
      >
        {#each segments as seg, i (i)}{#if seg.mark}<mark
              class="rounded-[4px] bg-[color-mix(in_oklch,var(--hue-todo)_20%,transparent)] text-transparent shadow-[0_0_0_2px_color-mix(in_oklch,var(--hue-todo)_20%,transparent)]"
              >{seg.text}</mark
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
        {onkeydown}
        {onpaste}
        {onbeforeinput}
        {oninput}
        {onkeyup}
        onclick={syncCaret}
        onselect={syncCaret}
        onscroll={syncCaret}
      />
    </div>
  </div>

  <div class={titleOnly || docked ? '' : 'ml-[34px] phone:ml-[38px]'}>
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

    {#if parsed && (parsed.spans.length > 0 || parsed.alternatives.length > 0 || parsed.ignored.length > 0)}
      <div class="flex flex-wrap items-center gap-1.5 pt-1.5" role="group" aria-label="How the words were read">
        {#each parsed.spans as s (s.key + s.kind)}
          {@const Icon = KIND_ICON[s.kind as UnderstoodKind]}
          <span
            class="{chipBase} {warmChip} pr-1 pl-2"
            title="Understood “{word(s)}” as {mark(s)}"
          >
            <Icon class="size-3" />
            <span class="opacity-70">{word(s)} →</span>
            {mark(s)}
            <button
              type="button"
              aria-label="Keep “{word(s)}” as text"
              title="Keep as text"
              onpointerdown={keepFocus}
              onclick={() => keepAsText(s.key)}
              class="grid size-4 cursor-pointer place-items-center rounded-full transition-colors duration-(--dur) ease-out hover:bg-hover"
            >
              <X class="size-3" />
            </button>
          </span>
        {/each}
        {#each parsed.alternatives as s (s.key + s.kind)}
          {@const Icon = KIND_ICON[s.kind as UnderstoodKind]}
          <button
            type="button"
            title="Another one wins · click to use this one"
            onpointerdown={keepFocus}
            onclick={() => useInstead(s)}
            class="{chipBase} cursor-pointer border border-dashed border-line-strong px-2 text-faint transition-colors duration-(--dur) ease-out hover:border-faint hover:text-muted"
          >
            <Icon class="size-3" />
            {word(s)} → {mark(s)} · use instead
          </button>
        {/each}
        {#each parsed.ignored as s (s.key + s.kind)}
          <button
            type="button"
            title="Click to read it again"
            onpointerdown={keepFocus}
            onclick={() => readAgain(s.key)}
            class="{chipBase} cursor-pointer border border-dashed border-line-strong px-2 text-faint transition-colors duration-(--dur) ease-out hover:border-faint hover:text-muted"
          >
            “{word(s)}” kept as text
            <Undo2 class="size-3" />
          </button>
        {/each}
      </div>
    {/if}

    {#snippet propertyChips(c: string)}
      <Chip
        class={c}
        square={docked}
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
          <ListPlus class={docked ? 'size-5' : 'size-3.5'} />
          <span class="max-w-40 truncate">{fields.newList}</span>
        {:else if chosenList}
          <ListGlyph emoji={chosenList.emoji} class={docked ? '[&_span]:text-base [&_svg]:size-5' : '[&_span]:text-sm [&_svg]:size-3.5'} />
          <span class="max-w-40 truncate">{chosenList.name}</span>
        {:else}
          <Inbox class={docked ? 'size-5' : 'size-3.5'} />
          Inbox
        {/if}
      </Chip>
      <Chip
        class={c}
        square={docked}
        bind:ref={whenChip}
        icon={fields.repeat ? Repeat : Calendar}
        tone={fields.date || fields.time ? 'warm' : 'plain'}
        hue="--hue-todo"
        aria-label="When: {whenLabel}"
        aria-haspopup="dialog"
        onpointerdown={keepFocus}
        onclick={() => {
          reveal(whenChip);
          whenOpen = true;
        }}
      >
        {docked ? dateChipLabel(fields, whenLabel) : whenLabel}
      </Chip>
      <Chip
        class={c}
        square={docked}
        aria-expanded={priorityOpen}
        bind:ref={priorityChip}
        icon={Flag}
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
        {fields.priority < 4 ? `P${fields.priority}` : 'Priority'}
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
          {@render propertyChips('flex-none scroll-mx-1 border-transparent bg-active')}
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
    {:else if !titleOnly}
    <div class="mt-1.5 flex flex-wrap items-center gap-1.5 border-t border-dashed border-line pt-1.5">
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
  <Menu bind:open={plusOpen} anchor={plusBtn} items={plusItems} label="More" side="top" />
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
  anchor={whenChip}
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
  saveDisabled={blocked}
  onsave={() => void dialogSave()}
  ondiscard={dialogDiscard}
  oncancel={dialogKeep}
/>
