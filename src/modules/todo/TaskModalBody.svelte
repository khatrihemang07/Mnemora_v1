<!--
  TaskModalBody: the desktop Task modal's content for one loaded Task, drawn inside TaskModal's shell
  (TaskSheetBody keeps the phone's sheet and the Task's editing session, and hands this what it needs).
  Main column: for a Sub-task the bordered parent pill "◇ Parent │ ⤷ n ›" (back to the parent), the
  diamond and the title (a click opens the title box, `titleBox`), the notes (a quiet "Notes" line, or
  the rendered text; clicking opens the live Markdown editor in the app font, blur or Esc leaves it;
  Enter in it is the field's own), Sub-tasks and Comments. The History list takes the column over (⋯ ›
  View history, Esc or Back returns). ⌘⌫ deletes the Task (with Undo) unless a field or the notes
  editor has the focus. ↑ ↓ and ⌘↑ ⌘↓ step through `stepper`. The side panel holds List · Date ·
  Priority; their pickers belong to the parent, which is told by `onlist`, `ondate` and `onpriority`.
-->
<script lang="ts">
  import { tick } from 'svelte';
  import type { Snippet } from 'svelte';
  import AlignLeft from '~icons/lucide/align-left';
  import ChevronRight from '~icons/lucide/chevron-right';
  import CornerDownRight from '~icons/lucide/corner-down-right';
  import Diamond from '~icons/lucide/diamond';
  import { useOwnerAttachments } from '../../lib/attachments/load';
  import type { Task, TodoList } from '../../lib/ipc/bindings';
  import { useSpellcheck } from '../../lib/settings/spellcheck';
  import ErrorBanner from '../../lib/ui/ErrorBanner.svelte';
  import MarkdownEditor from '../../lib/ui/MarkdownEditor.svelte';
  import MarkdownInline from '../../lib/ui/MarkdownInline.svelte';
  import MarkdownView from '../../lib/ui/MarkdownView.svelte';
  import TaskCheckbox from '../../lib/ui/TaskCheckbox.svelte';
  import type { editingHold } from '../../lib/editing-hold';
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
  import { deleteShortcutApplies, type PanelField, panelRows } from './task-modal';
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
    /** The notes as typed; written here while the editor is open. */
    notes: string;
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
    hold: ReturnType<typeof editingHold>;
    /** Lets go of a field once what was typed is saved. */
    letGo: (scope: 'title' | 'notes') => Promise<void>;
    saveError: unknown;
    /** The title box is open in place of the title. */
    titleEditing: boolean;
    /** The title box (CaptureBox and its Cancel / Save), drawn by the parent which owns its session. */
    titleBox: Snippet;
    /** The title has scrolled out of the column: the header names the Task. */
    stuck: boolean;
    titleDisplay?: HTMLElement | null;
    titleSentinel?: HTMLElement | null;
    listChip?: HTMLButtonElement | null;
    whenChip?: HTMLButtonElement | null;
    priorityChip?: HTMLButtonElement | null;
    onedittitle: () => void;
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
    notes = $bindable(),
    isOpen,
    checkboxTone,
    footerDone,
    repeat,
    skipTo,
    parentCrumb,
    stepper,
    editing,
    hold,
    letGo,
    saveError,
    titleEditing,
    titleBox,
    stuck,
    titleDisplay = $bindable(null),
    titleSentinel = $bindable(null),
    listChip = $bindable(null),
    whenChip = $bindable(null),
    priorityChip = $bindable(null),
    onedittitle,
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
  const titleLook = 'min-w-0 flex-1 pt-0.5 font-content text-[1.12rem] leading-[1.35] font-(weight:--display-weight)';
  const noteFiles = useOwnerAttachments(() => ({ kind: 'task_notes', id }));
  const spellcheck = useSpellcheck();
  let editor = $state<ReturnType<typeof MarkdownEditor> | null>(null);

  /** The notes editor is open (the notes show as rendered text, or a quiet "Notes" line, otherwise). */
  let notesEditing = $state(false);
  async function startNotes() {
    void hold.take('notes');
    notesEditing = true;
    await tick();
    editor?.focus();
  }
  /** Leaving the notes (blur or Esc): what was typed saves as it always has, and the editor gives way to the text. */
  function endNotes() {
    if (!notesEditing) return;
    notesEditing = false;
    void letGo('notes');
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

  /** For the sheet around, on Esc: the History list goes back to the Task, then the notes editor closes. True when it took the key. */
  export function escapeEdit(): boolean {
    if (historyOpen) {
      historyOpen = false;
      return true;
    }
    // The modal stays: the editor closes back to the text.
    if (notesEditing) {
      endNotes();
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

  const rows = $derived(panelRows(stored, todoClock.today, todoPrefs.timeFormat, list?.name ?? null));
</script>

<svelte:window onkeydowncapture={onkeydown} />

<!--
  The Notes (autosave on a pause). With nothing written: one quiet "Notes" line. Clicking it, or
  filled notes, mounts the Markdown editor in place (it grows with its text; no empty box); leaving it (blur or Esc)
  shows the notes as rendered text again, and clicking that edits. The files strip and the paperclip stay with it.
-->
{#snippet notesBlock()}
  {@const hasFiles = (noteFiles.data?.length ?? 0) > 0}
  {#snippet line()}
    <button
      type="button"
      onclick={() => void startNotes()}
      class="-ml-1 flex min-h-8 w-fit cursor-text items-center gap-2 rounded-sm px-1 text-sm text-muted transition-colors duration-(--dur) ease-out hover:text-ink"
    >
      <AlignLeft class="size-4" />Notes
    </button>
  {/snippet}
  {#if !notesEditing && notes.trim() === '' && !hasFiles}
    {@render line()}
  {:else}
    <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -- a bigger target for the editor; it has its own keyboard handling -->
    <div
      class="cursor-text [--md-cb-hue:var(--hue-todo)]"
      onclick={(e) => e.target === e.currentTarget && (notesEditing ? editor?.focus() : void startNotes())}
    >
      <NotesFiles taskId={id}>
        {#if notesEditing}
          <MarkdownEditor
            bind:this={editor}
            spellcheck={spellcheck.on}
            value={notes}
            onchange={(text) => {
              hold.take('notes');
              notes = text;
              editing.setNotes(text);
            }}
            onfocuschange={(focused) => {
              if (!focused) endNotes();
            }}
            onescape={() => {
              /* Esc reaches the sheet next, whose `escapeEdit` leaves the notes (so the modal stays). */
            }}
            label="Notes"
            placeholder="Notes (Markdown). - [ ] adds a checklist item"
            bare
            checklist
            class="text-[0.95rem] leading-[1.6]"
          />
        {:else if notes.trim() !== ''}
          <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -- the line below it is the keyboard way in -->
          <div
            class="selectable text-[0.95rem] leading-[1.6] [overflow-wrap:anywhere]"
            onclick={(e) => !(e.target as Element).closest('a, [role="checkbox"], input, label, button') && void startNotes()}
          >
            <MarkdownView source={notes} ontoggle={(lineNo) => ontick(lineNo)} />
          </div>
        {:else}
          {@render line()}
        {/if}
      </NotesFiles>
    </div>
  {/if}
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
      <!-- D31: the direct parent only, as a bordered pill; it goes back to the parent. -->
      <button
        type="button"
        aria-label="Parent task: {parentCrumb.title}. Open it"
        onclick={onopenparent}
        class="-mb-1 flex min-h-7 w-fit max-w-full cursor-pointer items-center gap-1.5 rounded-full border border-line-strong px-2.5 text-xs text-muted
          transition-colors duration-(--dur) ease-out hover:bg-hover hover:text-ink"
      >
        <Diamond class="size-3 shrink-0" />
        <span class="min-w-0 truncate font-content">{parentCrumb.title}</span>
        {#if stepper.siblingsQuery.data}
          <span aria-hidden="true" class="h-3.5 w-px shrink-0 bg-line-strong"></span>
          <span class="inline-flex shrink-0 items-center gap-0.5 tabular-nums">
            <CornerDownRight class="size-3" />{stepper.siblingsQuery.data.length}
          </span>
        {/if}
        <ChevronRight class="size-3.5 shrink-0" />
      </button>
    {/if}
    <div class="flex items-start gap-2.5">
      <TaskCheckbox
        checked={!isOpen}
        wont={stored.state === 'wont'}
        label={isOpen ? 'Complete this Task' : 'Reopen this Task'}
        tone={checkboxTone}
        onchange={ontoggle}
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
          onclick={(e) => !(e.target as Element).closest('a') && onedittitle()}
          onkeydown={(e) => {
            if (e.key === 'Enter' || e.key === ' ') {
              e.preventDefault();
              onedittitle();
            }
          }}
        >
          <MarkdownInline source={title} />
        </div>
      {/if}
    </div>
    <i bind:this={titleSentinel} aria-hidden="true" class="-mt-px block h-px"></i>

    {@render notesBlock()}
    {#if saveError !== null}
      <ErrorBanner
        error={saveError}
        message="Couldn't save this Task. Your text is safe here."
        onretry={() => void editing.flush()}
      />
    {/if}

    <div class="flex flex-col gap-3.5 border-t border-line pt-2.5">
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
  heading={addedHeading(stored.created_at, todoClock.today)}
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
