<!--
  TaskSheetBody: one Task, open for reading and editing. From the top: the diamond and the title
  (a CaptureBox quick edit: words are read as you type; Enter or leaving saves), the chips List ·
  When · Priority, the notes in the live Markdown editor (in the app Font), Comments
  with a composer, a History fold (latest line and "Show all"), and a footer with "Created … · Done …"
  and the ⋯ menu. Everything autosaves: title and notes 600 ms after the last keystroke, as one
  editing session per opening, and when the sheet closes. ⌘↑ / ⌘↓ switch to the previous or next Task
  of the list behind it, ⌘↵ and Esc close (so does Enter in the notes on desktop; Shift+Enter is a new line). A failed save keeps the text and says so.
  The title is the exception to autosave: clicking it opens a CaptureBox that saves with Save or Enter, and
  leaving with changes asks. On a desktop the box sits in place with a border and Cancel / Save under it. On a
  phone it becomes the full-screen "Edit task" view (← · Edit task · Save, the title filling the space down to
  the Notes above the keyboard; chips, Comments, History and the footer are hidden), and the sheet is forced
  full. ←, Android Back and Esc leave it (asking when changed), and closing the sheet asks first too.
-->
<script lang="ts">
  import { createQuery } from '@tanstack/svelte-query';
  import { onDestroy, onMount, tick, untrack } from 'svelte';
  import ArrowLeft from '~icons/lucide/arrow-left';
  import CircleX from '~icons/lucide/circle-x';
  import Ellipsis from '~icons/lucide/ellipsis';
  import Flag from '~icons/lucide/flag';
  import Inbox from '~icons/lucide/inbox';
  import SkipForward from '~icons/lucide/skip-forward';
  import Trash2 from '~icons/lucide/trash-2';
  import X from '~icons/lucide/x';
  import type { Task } from '../../lib/ipc/bindings';
  import { queryClient } from '../../lib/ipc/query-client';
  import { IpcError } from '../../lib/ipc/unwrap';
  import { keyboard } from '../../lib/keyboard.svelte';
  import { interceptBack } from '../../lib/router/back-button.svelte';
  import { setTimer } from '../../lib/timing';
  import { viewport } from '../../lib/viewport.svelte';
  import { cssPx } from '../../lib/ui/css-px';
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
  import { notifyError } from '../../lib/ui/toast';
  import { todoClock } from './clock.svelte';
  import { plainTitle } from './notes';
  import { titleMaxHeight, titleSavable } from './capture';
  import CaptureBox from './CaptureBox.svelte';
  import CommentsSection from './CommentsSection.svelte';
  import { isOverdue, stampLabel, taskRepeat, whenChipLabel } from './dates';
  import HistorySection from './HistorySection.svelte';
  import ListGlyph from './ListGlyph.svelte';
  import ListPicker from './ListPicker.svelte';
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
  import { IDLE_KEYS, reduceKey } from './task-keymap';
  import { inSheetScope } from './task-keys.svelte';
  import { remoteDeletes } from './remote-delete';
  import { taskSheet } from './task-sheet.svelte';
  import { nextText } from './dates';
  import { priorityTone, PRIORITY_NAMES } from './tasks';
  import { understoodMarks } from './understood';
  import WhenHost from './WhenHost.svelte';

  /** `setFull` asks the sheet around to open fully (the phone's Edit task view) or go back to part. */
  let { id, setFull }: { id: string; setFull?: (full: boolean) => void } = $props();

  const query = createQuery(() => taskQuery(id));
  const sidebar = createQuery(() => listsQuery());
  const stored = $derived(query.data);
  // The words capture understood in the title are underlined while the fields still match them.
  const marks = $derived(
    stored?.understood
      ? understoodMarks(stored, {
          today: todoClock.today,
          timeFormat: todoPrefs.timeFormat,
          listName: (lid) => sidebar.data?.lists.find((e) => e.list.id === lid)?.list.name ?? null,
        })
      : [],
  );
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

  let box = $state<ReturnType<typeof CaptureBox> | null>(null);
  /** The title as typed in the box, for Save to know whether anything changed. */
  let draft = $state('');
  const savable = $derived(stored ? titleSavable(draft, stored.title) : false);
  /** The phone's full-screen Edit task view (on a desktop the title edits in place). */
  const editView = $derived(titleEditing && viewport.isPhone);

  async function editTitle() {
    // Notes typed just before are saved first, so the title box starts with nothing pending.
    await editing?.flush();
    void hold.take('title');
    titleEditing = true;
    setFull?.(true);
  }

  /** The title box is done (saved or closed): the sheet shows the stored title from now on, at part height. */
  function endTitleEdit() {
    titleEditing = false;
    setFull?.(false);
    void letGo('title');
    // Focus goes back to the title, not to the checkbox (where Enter would complete the Task).
    void tick().then(() => titleDisplay?.focus({ preventScroll: true }));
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

  /** ←, Back, Esc and Cancel: leaves the title edit, asking first when the title changed. */
  async function leaveEdit() {
    if ((await box?.requestLeave()) ?? true) endTitleEdit();
  }
  /** Save: what Enter does; the box ends the edit itself once saved. */
  async function saveEdit() {
    await box?.saveNow();
  }
  /** For the sheet around, before it closes: true when it may. */
  export async function requestLeave(): Promise<boolean> {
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

  // Android Back leaves the Edit task view instead of closing the sheet.
  $effect(() => {
    if (!editView) return;
    return interceptBack(() => void leaveEdit());
  });

  // The title box fills the space between the header and the Notes, above the keyboard.
  let headerH = $state(0);
  let notesH = $state(0);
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
    titleMax = titleMaxHeight({ sheetH, header: headerH, notes: notesH, spacing: pad + gaps + safe + status });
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
  let listOpen = $state(false);
  let whenOpen = $state(false);
  let priorityOpen = $state(false);
  let menuOpen = $state(false);

  const items = $derived<MenuItem[]>([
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
      separatorBefore: isOpen,
      onselect: () => void remove(),
    },
  ]);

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
      { typing: false, overlay: false, sheet: true, target: 'ring', taskOpen: false, onControl: false },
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
  /** Buttons beside the title box must not take its focus: that would count as clicking away. */
  const keepFocus = (e: Event) => e.preventDefault();
</script>

<svelte:window onkeydowncapture={onkeydown} onpointerdowncapture={noteScrimPress} />

<!-- The title saves through CaptureBox's quick edit, so its word chips and reading apply here too. -->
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
        ontext={(t) => (draft = t)}
        class="{titleLook} {isOpen ? '' : 'text-muted'}"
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

<!-- The Notes editor, the same in the sheet and in the Edit task view (`cap` keeps it to a few lines there). -->
{#snippet notesBlock(cap: boolean)}
  <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -- a bigger target for the editor; it has its own keyboard handling -->
  <div
    class="cursor-text border-t border-line pt-2.5 [--md-cb-hue:var(--hue-todo)] {cap ? 'max-h-28 overflow-y-auto' : ''}"
    onclick={(e) => e.target === e.currentTarget && editor?.focus()}
  >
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
  </div>
{/snippet}

<div bind:this={sheetRoot} data-task-sheet class="flex flex-col gap-3 px-4 pt-3 pb-3.5 phone:min-h-full phone:px-3.5 phone:pt-6">
  {#if query.isPending || !stored || !editing}
    {#if query.isError}
      <ErrorBanner message="The Task couldn't load." error={query.error} onretry={() => query.refetch()} />
    {:else}
      <div class="flex flex-col gap-3 py-2">
        <Skeleton class="h-6 w-64" />
        <Skeleton class="h-5 w-40" />
        <Skeleton class="h-20 w-full" />
      </div>
    {/if}
  {:else if editView}
    <div bind:clientHeight={headerH} class="flex items-center gap-1">
      <IconButton icon={ArrowLeft} label="Back" class="-ml-1 size-11" onclick={() => void leaveEdit()} />
      <span class="flex-1 text-sm font-medium text-muted">Edit task</span>
      <Button variant="ghost" disabled={!savable} onmousedown={keepFocus} onclick={() => void saveEdit()}>Save</Button>
    </div>
    <div class="flex items-start gap-2.5">
      <TaskCheckbox
        checked={!isOpen}
        wont={stored.state === 'wont'}
        label={isOpen ? 'Complete this Task' : 'Reopen this Task'}
        tone={isOpen && stored.priority < 4 ? priorityTone(stored.priority) : overdue ? 'overdue' : 'plain'}
        onchange={() => void toggleDone()}
        class="mt-0.5"
      />
      {@render titleBox()}
    </div>
    <div bind:clientHeight={notesH}>
      {@render notesBlock(true)}
    </div>
  {:else}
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
          <MarkdownInline source={title} {marks} />
        </div>
      {/if}
      <IconButton icon={X} label="Close" size="sm" onclick={() => void closeSheet()} class="-mr-1 phone:-my-2 phone:size-11" />
    </div>

    <div class="flex flex-wrap gap-1.5">
      <Chip
        bind:ref={listChip}
        aria-label="List: {list?.name ?? 'Inbox'}. Move to another list"
        aria-haspopup="dialog"
        onclick={() => (listOpen = true)}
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

    {@render notesBlock(false)}
    {#if saveError !== null}
      <ErrorBanner
        error={saveError}
        message="Couldn't save this Task. Your text is safe here."
        onretry={() => void editing?.flush()}
      />
    {/if}

    <div class="flex flex-col gap-3.5 border-t border-line pt-2.5">
      <CommentsSection taskId={id} />
      <HistorySection taskId={id} />
    </div>

    <div class="flex items-center gap-2.5 border-t border-line pt-2 text-[0.72rem] text-faint phone:mt-auto">
      <span>
        Created {stampLabel(stored.created_at, todoClock.today, todoPrefs.timeFormat, false)}{#if footerDone}{' · '}{footerDone}{/if}
      </span>
      <span class="flex-1"></span>
      <IconButton bind:ref={moreButton} icon={Ellipsis} label="Task actions" size="sm" onclick={() => (menuOpen = true)} />
    </div>
  {/if}
</div>

{#if stored && current}
  <Menu bind:open={menuOpen} anchor={moreButton} {items} label="Task actions" side="top" />
  <ListPicker
    bind:open={listOpen}
    anchor={listChip}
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
