<!--
  TaskModalBody: the desktop Task modal's content for one loaded Task, drawn inside TaskModal's shell
  (TaskSheetBody keeps the phone's sheet and the Task's editing session, and hands this what it needs).
  Main column: for a Sub-task the bordered parent box "◇ Parent │ ⤷ n ›" (both halves go back to
  the parent; each lights on its own), the
  diamond, and beside it the title with the notes right under it (a quiet "Notes" line, or the
  rendered text, 13px grey), then Sub-tasks and Comments. A click on the title or the notes edits both
  in one bordered box (`titleBox` and the Markdown editor) with Cancel and Save under it; nothing is
  stored until Save or ↵ in the title, and leaving the box asks about changes. The History list takes
  the column over (⋯ › View history, Esc or Back returns). ⌘⌫ deletes the Task (with Undo) unless a
  field or the notes editor has the focus. ↑ ↓ and ⌘↑ ⌘↓ step through `stepper`. The side panel holds
  List · Date · Priority; their pickers belong to the parent, which is told by `onlist`, `ondate` and
  `onpriority`.
-->
<script lang="ts">
  import { tick } from 'svelte';
  import type { Snippet } from 'svelte';
  import AlignLeft from '~icons/lucide/align-left';
  import ChevronRight from '~icons/lucide/chevron-right';
  import CornerDownRight from '~icons/lucide/corner-down-right';
  import Diamond from '~icons/lucide/diamond';
  import type { Task, TodoList } from '../../lib/ipc/bindings';
  import { useSpellcheck } from '../../lib/settings/spellcheck';
  import ErrorBanner from '../../lib/ui/ErrorBanner.svelte';
  import MarkdownEditor from '../../lib/ui/MarkdownEditor.svelte';
  import MarkdownInline from '../../lib/ui/MarkdownInline.svelte';
  import MarkdownView from '../../lib/ui/MarkdownView.svelte';
  import Button from '../../lib/ui/Button.svelte';
  import TaskCheckbox from '../../lib/ui/TaskCheckbox.svelte';
  import Tooltip from '../../lib/ui/Tooltip.svelte';
  import { todoClock } from './clock.svelte';
  import CommentsSection from './CommentsSection.svelte';
  import { addedHeading, type taskRepeat, nextText } from './dates';
  import HistorySection from './HistorySection.svelte';
  import { plainTitle } from './notes';
  import NotesFiles from './NotesFiles.svelte';
  import { todoPrefs } from './prefs.svelte';
  import SubtasksSection from './SubtasksSection.svelte';
  import { setTaskWhen, skipRepeating, wontDoTask } from './task-actions';
  import type { TaskEditing } from './task-editing';
  import { inSheetScope } from './task-keys.svelte';
  import { focusLeftBox, titleEdgeKey } from './task-edit-view';
  import {
    deleteShortcutApplies,
    MODAL_TITLE_LOOK,
    type PanelField,
    panelRows,
    previewTask,
    type WhenPreview,
  } from './task-modal';
  import TaskModal from './TaskModal.svelte';
  import TaskModalMenu from './TaskModalMenu.svelte';
  import TaskModalPanel from './TaskModalPanel.svelte';
  import { taskSheet } from './task-sheet.svelte';
  import type { TaskStepper } from './task-stepping.svelte';

  interface Props {
    /** The Task as stored, and as shown (with the text being edited). */
    stored: Task;
    current: Task;
    list: TodoList | null;
    title: string;
    /** The notes as stored (and as ticked). */
    notes: string;
    /** The notes as typed in the box; written here. */
    notesDraft: string;
    isOpen: boolean;
    checkboxTone: 'plain' | 'p1' | 'p2' | 'p3' | 'overdue';
    /** "Done Today 09:12" or "Won’t do …" for a closed Task. */
    footerDone: string | null;
    repeat: ReturnType<typeof taskRepeat>;
    /** The repeating Task's next date (`YYYY-MM-DD`), or null. */
    skipTo: string | null;
    parentCrumb: { id: string; title: string } | null;
    stepper: TaskStepper;
    editing: TaskEditing<Task>;
    saveError: unknown;
    /** The one box is open: the title and the notes are being edited. */
    titleEditing: boolean;
    /** Which field the box opened on. */
    boxFocus: 'title' | 'notes';
    /** There is a change that can be saved. */
    savable: boolean;
    /** The When read from the title as it is typed, for the side panel. */
    preview: WhenPreview | null;
    onsave: () => void;
    oncancel: () => void;
    /** Focus left the box. */
    onleave: () => void;
    /** The title box (CaptureBox), drawn by the parent which owns its session. */
    titleBox: Snippet;
    /** The title has scrolled out of the column: the header names the Task. */
    stuck: boolean;
    titleDisplay?: HTMLElement | null;
    titleSentinel?: HTMLElement | null;
    listChip?: HTMLButtonElement | null;
    whenChip?: HTMLButtonElement | null;
    priorityChip?: HTMLButtonElement | null;
    /** Opens the one box with the cursor in the title or the notes. */
    onedit: (focus: 'title' | 'notes') => void;
    ontoggle: () => void;
    onremove: () => void;
    oncopy: () => void;
    onclose: () => void;
    onopenparent: () => void;
    onopenlist: () => void;
    /** A checklist box ticked in the rendered notes. */
    ontick: (line: number) => void;
    /** The side panel field whose picker is open. */
    activeField: PanelField | null;
    ondateclear: () => void;
    /** The panel's rows and the ⋯ menu's Move to… ask the parent to open its pickers. */
    onlist: () => void;
    ondate: () => void;
    onpriority: () => void;
  }
  let {
    stored,
    current,
    list,
    title,
    notes,
    notesDraft = $bindable(),
    isOpen,
    checkboxTone,
    footerDone,
    repeat,
    skipTo,
    parentCrumb,
    stepper,
    editing,
    saveError,
    titleEditing,
    boxFocus,
    savable,
    preview,
    onsave,
    oncancel,
    onleave,
    titleBox,
    stuck,
    titleDisplay = $bindable(null),
    titleSentinel = $bindable(null),
    listChip = $bindable(null),
    whenChip = $bindable(null),
    priorityChip = $bindable(null),
    onedit,
    ontoggle,
    onremove,
    oncopy,
    onclose,
    onopenparent,
    onopenlist,
    ontick,
    onlist,
    ondate,
    onpriority,
    activeField,
    ondateclear,
  }: Props = $props();

  const id = $derived(stored.id);
  const spellcheck = useSpellcheck();
  let editor = $state<ReturnType<typeof MarkdownEditor> | null>(null);

  // --- The one box -------------------------------------------------------------------------------
  let box = $state<HTMLElement | null>(null);
  $effect(() => {
    if (titleEditing && boxFocus === 'notes') editor?.focus();
  });
  /** A mouse button is down: what a click leads to must not move under it. */
  let pressed = false;
  /** The last press was on the modal's scrim. */
  let pressedScrim = false;
  function closeIfLeft(from: Element) {
    // The read view's own buttons vanish as the box opens: that is not leaving it.
    if (!titleEditing || !from.isConnected) return;
    const now = document.activeElement;
    const dialog = now?.closest('[role="dialog"]');
    if (
      focusLeftBox({
        inBox: !!now && !!box?.contains(now),
        inMenu: !!now?.closest('[role="menu"], [role="listbox"]'),
        inOtherDialog: !!dialog && !dialog.contains(box),
        onScrim: pressedScrim,
      })
    ) {
      onleave();
    }
  }
  function boxFocusOut(e: FocusEvent) {
    const from = e.target;
    if (!titleEditing || !(from instanceof Element)) return;
    if (e.relatedTarget instanceof Node && box?.contains(e.relatedTarget)) return;
    const check = () => setTimeout(() => closeIfLeft(from), 0);
    if (pressed) window.addEventListener('pointerup', check, { once: true, capture: true });
    else check();
  }
  /** A press on the box's own padding keeps the cursor where it is. */
  function holdFocus(e: MouseEvent) {
    if (titleEditing && !(e.target as Element).closest('textarea, input, .cm-editor, button, a, [role="checkbox"]')) {
      e.preventDefault();
    }
  }
  function titleKeys(e: KeyboardEvent) {
    const field = e.target;
    if (!titleEditing || !(field instanceof HTMLTextAreaElement)) return;
    const to = titleEdgeKey(e, {
      selectionStart: field.selectionStart,
      selectionEnd: field.selectionEnd,
      selectionDirection: field.selectionDirection,
      length: field.value.length,
    });
    if (!to) return;
    e.preventDefault();
    field.setSelectionRange(...to);
  }
  /** Puts the cursor back in the box (after "Keep editing"). */
  export function focusBox() {
    box?.querySelector('textarea')?.focus();
  }

  let menuOpen = $state(false);
  let moreButton = $state<HTMLButtonElement | null>(null);
  /** The main column shows the History list (⋯ › View history); Esc or Back returns. */
  let historyOpen = $state(false);
  /** The strip under the main column's scroller, where the Comment composer pins. */
  let dock = $state<HTMLElement | null>(null);
  let commentsSection = $state<ReturnType<typeof CommentsSection> | null>(null);

  // 💬 / C: once the Task has loaded, the cursor goes to the Comment box.
  $effect(() => {
    if (!taskSheet.wantsComment) return;
    taskSheet.wantsComment = false;
    // A frame later, so the Dialog's own opening focus does not take it back.
    void tick().then(() => requestAnimationFrame(() => commentsSection?.focusComposer()));
  });

  /** For the sheet around, on Esc: the History list goes back to the Task. True when it took the key. */
  export function escapeEdit(): boolean {
    if (historyOpen) {
      historyOpen = false;
      return true;
    }
    return false;
  }

  /** ⌘⌫ deletes the Task (with Undo), as the ⋯ menu does, unless a field or the notes editor has the focus. */
  function onkeydown(e: KeyboardEvent) {
    if (!inSheetScope(e.target)) return;
    if (deleteShortcutApplies(e, e.target instanceof Element ? e.target : null)) {
      e.preventDefault();
      e.stopPropagation();
      onremove();
    }
  }

  const rows = $derived(
    panelRows(previewTask(stored, preview), todoClock.today, todoPrefs.timeFormat, list?.name ?? null),
  );
</script>

<svelte:window
  onkeydowncapture={onkeydown}
  onpointerdowncapture={(e) => {
    pressed = true;
    pressedScrim = e.target instanceof Element && e.target.matches('[data-sheet-scrim]');
  }}
  onpointerupcapture={() => (pressed = false)}
  onpointercancelcapture={() => (pressed = false)}
/>

<!--
  The notes, right under the title. Read: one quiet "Notes" line, or the rendered text (a tick works
  in place), a click on either opens the box. In the box: the Markdown editor. The files strip and the
  paperclip stay with them, and a paste or a drop of files attaches, in both.
-->
{#snippet notesBlock()}
  {#snippet line()}
    <button
      type="button"
      onclick={() => onedit('notes')}
      class="-ml-1 flex min-h-5 w-fit cursor-text items-center gap-1.5 rounded-sm px-1 text-[0.8125rem] text-muted transition-colors duration-(--dur) ease-out hover:text-ink"
    >
      <AlignLeft class="size-3.5" />Notes
    </button>
  {/snippet}
  <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -- a bigger target for the editor; it has its own keyboard handling -->
  <div
    class="cursor-text [--md-cb-hue:var(--hue-todo)]"
    onclick={(e) => e.target === e.currentTarget && (titleEditing ? editor?.focus() : onedit('notes'))}
  >
    <!-- While reading, the paperclip hangs at the top right, so it adds no row between the title,
         the notes and the Sub-tasks. -->
    <NotesFiles
      taskId={id}
      class={titleEditing ? '' : 'relative'}
      attachClass={titleEditing ? undefined : 'absolute -top-1 right-0'}
    >
      {#if titleEditing}
        <div class="flex items-start gap-1.5 text-muted">
          {#if notesDraft === ''}<AlignLeft class="mt-1 size-3.5 shrink-0" />{/if}
          <div class="min-w-0 flex-1">
            <MarkdownEditor
              bind:this={editor}
              spellcheck={spellcheck.on}
              value={notesDraft}
              onchange={(text) => (notesDraft = text)}
              onescape={() => {
                /* Esc reaches the sheet next, which leaves the box (so the modal stays). */
              }}
              label="Notes"
              placeholder="Notes"
              bare
              checklist
              quiet
            />
          </div>
        </div>
      {:else if notes.trim() !== ''}
        <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -- the title is the keyboard way into the box -->
        <div
          class="selectable pr-9 [overflow-wrap:anywhere]"
          onclick={(e) => !(e.target as Element).closest('a, [role="checkbox"], input, label, button') && onedit('notes')}
        >
          <MarkdownView quiet source={notes} ontoggle={(lineNo) => ontick(lineNo)} />
        </div>
      {:else}
        {@render line()}
      {/if}
    </NotesFiles>
  </div>
{/snippet}

<TaskModal
  bind:dock
  list={list ? { name: list.name, emoji: list.emoji } : null}
  title={plainTitle(title)}
  {stuck}
  canPrev={stepper.steps.prev !== null}
  canNext={stepper.steps.next !== null}
  onprev={() => stepper.step(-1)}
  onnext={() => stepper.step(1)}
  onlist={onopenlist}
  {onclose}
  onmore={() => (menuOpen = true)}
  bind:moreRef={moreButton}
  dimmed={titleEditing}
  showHistory={historyOpen}
  onback={() => (historyOpen = false)}
>
  {#snippet mark()}
    <TaskCheckbox
      checked={!isOpen}
      wont={stored.state === 'wont'}
      label={isOpen ? 'Complete this Task' : 'Reopen this Task'}
      tone={checkboxTone}
      onchange={ontoggle}
    />
  {/snippet}
  <div class="flex flex-col gap-3">
    {#if parentCrumb}
      <!-- D31: the direct parent only, as a bordered box in two halves; each goes back to the parent. -->
      {@const half = 'flex cursor-pointer items-center transition-colors duration-(--dur) ease-out hover:bg-hover hover:text-ink'}
      <div class="-mb-1 flex h-7 w-fit max-w-full items-stretch rounded-chip border border-line-strong text-xs text-muted">
        <button
          type="button"
          aria-label="Parent task: {parentCrumb.title}. Open it"
          onclick={onopenparent}
          class="{half} min-w-0 gap-1.5 rounded-l-chip px-2"
        >
          <Diamond class="size-3 shrink-0" />
          <span class="min-w-0 truncate">{parentCrumb.title}</span>
        </button>
        <span aria-hidden="true" class="my-1.5 w-px shrink-0 bg-line-strong"></span>
        <Tooltip label="Open sub-tasks">
          {#snippet trigger({ props })}
            <button
              {...props}
              type="button"
              aria-label="Open sub-tasks of {parentCrumb.title}"
              onclick={onopenparent}
              class="{half} shrink-0 gap-0.5 rounded-r-chip px-1.5 tabular-nums"
            >
              {#if stepper.siblingsQuery.data}
                <CornerDownRight class="size-3" />{stepper.siblingsQuery.data.length}
              {/if}
              <ChevronRight class="size-3.5" />
            </button>
          {/snippet}
        </Tooltip>
      </div>
    {/if}
    <div class="grid grid-cols-[auto_minmax(0,1fr)] items-start gap-x-3">
      <TaskCheckbox
        checked={!isOpen}
        wont={stored.state === 'wont'}
        label={isOpen ? 'Complete this Task' : 'Reopen this Task'}
        tone={checkboxTone}
        onchange={ontoggle}
        class="mt-0.5"
      />
      <div class="min-w-0">
        <!-- The border is always there, unpainted, so opening the box moves no text. -->
        <!-- svelte-ignore a11y_no_static_element_interactions -- only watches focus, presses and keys -->
        <div
          bind:this={box}
          onmousedown={holdFocus}
          data-task-editbox={titleEditing ? '' : undefined}
          onfocusout={boxFocusOut}
          onkeydown={titleKeys}
          class="-mx-[9px] -mt-[5px] rounded-md border px-2 py-1 {titleEditing ? 'border-line-strong' : 'border-transparent'}"
        >
          {#if titleEditing}
            <div class="flex">{@render titleBox()}</div>
          {:else}
            <!-- svelte-ignore a11y_click_events_have_key_events -- Enter and Space are handled below -->
            <div
              bind:this={titleDisplay}
              role="button"
              tabindex="0"
              aria-label="Title: {plainTitle(title)}. Edit"
              class="{MODAL_TITLE_LOOK} cursor-text [overflow-wrap:anywhere] {isOpen ? '' : 'text-muted'}"
              onclick={(e) => !(e.target as Element).closest('a') && onedit('title')}
              onkeydown={(e) => {
                if (e.key === 'Enter' || e.key === ' ') {
                  e.preventDefault();
                  onedit('title');
                }
              }}
            >
              <MarkdownInline source={title} />
            </div>
          {/if}
          <i bind:this={titleSentinel} aria-hidden="true" class="-mt-px block h-px"></i>
          <div class="mt-1">{@render notesBlock()}</div>
        </div>
        {#if titleEditing}
          <!-- Pressing them must not take focus from the box: that would count as leaving it. -->
          <div class="-mr-[9px] mt-3 flex justify-end gap-2">
            <Button variant="ghost" class="h-8 bg-active" onmousedown={(e) => e.preventDefault()} onclick={oncancel}>
              Cancel
            </Button>
            <Button variant="primary" class="h-8" disabled={!savable} onmousedown={(e) => e.preventDefault()} onclick={onsave}>
              Save
            </Button>
          </div>
        {/if}
      </div>
    </div>

    {#if saveError !== null}
      <ErrorBanner
        error={saveError}
        message="Couldn't save this Task. Your text is safe here."
        onretry={() => void editing.flush()}
      />
    {/if}

    <!-- Under the title's words; the section headers' chevrons hang back into the tick's column. -->
    <div class="flex flex-col gap-3.5 pl-7.5 {titleEditing ? 'pt-1.5' : '-mt-[5px]'}">
      <SubtasksSection parent={stored} />
      <CommentsSection bind:this={commentsSection} taskId={id} {dock} />
    </div>
  </div>
  {#snippet history()}
    <h2 class="text-base font-semibold text-ink">History</h2>
    <div class="flex flex-col gap-3 text-base text-muted">
      {#if footerDone}<p>{footerDone}</p>{/if}
      <HistorySection taskId={id} plain />
    </div>
  {/snippet}
  {#snippet panel()}
    <TaskModalPanel
      {rows}
      list={list ? { emoji: list.emoji } : null}
      editable={isOpen}
      active={activeField}
      {ondateclear}
      bind:listRef={listChip}
      bind:dateRef={whenChip}
      bind:priorityRef={priorityChip}
      {onlist}
      {ondate}
      {onpriority}
    />
  {/snippet}
</TaskModal>

<TaskModalMenu
  bind:open={menuOpen}
  anchor={moreButton}
  heading={addedHeading(stored.created_at, todoClock.today, todoPrefs.timeFormat)}
  {isOpen}
  repeating={repeat !== null}
  skipTo={skipTo ? nextText(skipTo, todoClock.today) : null}
  subtask={parentCrumb !== null}
  actions={{
    'complete-one': ontoggle,
    skip: () => void skipRepeating(current),
    stop: () => void setTaskWhen(current, stored.due_date, stored.due_time, null),
    wont: () => void wontDoTask(current),
    copy: oncopy,
    move: onlist,
    history: () => (historyOpen = true),
    delete: onremove,
  }}
/>
