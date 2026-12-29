<!--
  ComposerDock: the writing box docked at the bottom of the Journal, as wide as the text column.
  It is EntryComposer (which holds the writing, saving, finishing and discarding rules) wired to the
  Journal: the date chip is the nav's `composerDate`, a finished Entry slides into its Page (it is
  hidden from the feed until then), ↑ in an empty box hands the keyboard focus to the newest Entry (so does Esc, which keeps the text),
  and leaving with text that failed to save asks first. On a phone, Back finishes what you are writing instead of leaving the Journal.
  While Todo is on, the box can write a task comment (`CommentMode`): its text is kept as a draft as it
  is typed, a kept comment comes back into an empty box, and a written comment asks before the screen
  changes (post, discard or keep editing). With Todo off a kept comment waits in its draft.
-->
<script lang="ts">
  import { onDestroy, onMount, untrack } from 'svelte';
  import type { PendingFiles } from '../../lib/attachments/pending.svelte';
  import { draftStorage } from '../../lib/kept-drafts';
  import { blockNavigation, interceptBack } from '../../lib/router';
  import { useJournalSource } from '../../lib/router/journal-source';
  import UnsavedDialog from '../../lib/ui/UnsavedDialog.svelte';
  import { viewport } from '../../lib/viewport.svelte';
  import { commentDrafts, exitFinishes, needsAsk } from './comment-mode';
  import { CommentLeaveQuestion, CommentMode } from './comment-mode.svelte';
  import EntryComposer from './EntryComposer.svelte';
  import { type ActiveEditor, journalLeaveGuard, useEditing } from './editing.svelte';
  import { useFocus } from './focus.svelte';
  import { useNav } from './navigation.svelte';
  import { newEntry } from './new-entry.svelte';
  import { invalidateJournal } from './queries';

  let { class: cls = '' }: { class?: string } = $props();

  const editing = useEditing();
  const nav = useNav();
  const focus = useFocus();
  const source = useJournalSource();
  /** Todo's comments are offered only while Todo is on: the shell gives its contribution then. */
  const todoOn = $derived(source?.comments != null);
  const commentMode = new CommentMode<PendingFiles>(() => source?.comments ?? null, commentDrafts(draftStorage));
  // "Keep editing" goes back to writing, once the dialog has handed the focus back.
  const commentQuestion = new CommentLeaveQuestion(() => setTimeout(() => composer?.focus()));
  let text = $state('');
  let error = $state<unknown>(null);
  let focused = $state(false);
  let attached = $state(false);
  let composer = $state<ReturnType<typeof EntryComposer> | null>(null);
  let restoring = false;
  // The editor that last had focus: the phone bar drives it, and it stops being "active" with this box.
  let editor: ActiveEditor | null = null;

  onMount(() => {
    nav.focusComposer = () => composer?.focus();
    nav.compose = () => {
      // Text already written keeps its date; an empty box starts on Today.
      if (!composer?.hasContent()) nav.composerDate = null;
      composer?.focus();
    };
    newEntry.boxCommenting = () => commentMode.commenting;
    return () => {
      newEntry.boxCommenting = null;
      nav.focusComposer = null;
      nav.compose = null;
    };
  });

  onDestroy(() => {
    if (editing.active === editor) editing.active = null;
  });

  // Text that failed to save is the one thing worth asking about before leaving.
  $effect(() => {
    if (error === null || !text.trim()) return;
    return blockNavigation(() => journalLeaveGuard.ask());
  });

  // A comment that is written or attached asks before the screen changes: post, discard or keep editing.
  const askAboutComment = $derived(needsAsk(commentMode.comment, text, attached));
  $effect(() => {
    if (!askAboutComment) return;
    return blockNavigation(() => answerCommentQuestion());
  });

  async function answerCommentQuestion(): Promise<boolean> {
    const answer = await commentQuestion.ask();
    if (answer === 'keep') return false;
    if (answer === 'discard') {
      composer?.discardComment();
      return true;
    }
    return (await composer?.sendComment()) === true;
  }

  // Todo off: a comment waits in its draft and the box shows Journal lines again. Todo on (or at
  // start): a kept comment comes back into a box that holds nothing; if text was typed first it stays
  // a Journal line and the comment waits until the box is empty again. While the New entry sheet is
  // open (a phone keeps this box mounted beside the page it opens over) the comment is the sheet's:
  // this box lets it go and reads what is kept again afterwards, so it never shows a posted one.
  // Files wait with the comment and are never left behind in a Journal line. A long-press on the
  // Journal tab does not open the sheet over a box that holds a comment (`newEntry.longPress`).
  $effect(() => {
    if (!todoOn || newEntry.open) {
      if (commentMode.commenting) untrack(() => composer?.parkComment(commentMode));
      return;
    }
    if (commentMode.commenting || text.trim() || attached || restoring || !composer) return;
    restoring = true;
    void composer.restoreComment().finally(() => (restoring = false));
  });

  // On a phone, Back finishes what you are writing instead of leaving the Journal. A comment is
  // not finished by Back: its screen-change question (above) handles it.
  $effect(() => {
    if (!viewport.isPhone || !focused || !text.trim()) return;
    if (!exitFinishes('back', commentMode.commenting)) return;
    return interceptBack(() => void composer?.finish());
  });

  /** Esc: the draft stays (it is saved as the box loses focus) and the newest Entry on the Page in view takes the focus. */
  async function leaveToFeed() {
    if (!(await focus.fromView())) composer?.blur();
  }

  /**
   * ↑ with the caret on the box's first line (capture phase, before the editor treats it as a caret
   * move) leaves for the newest Entry; what is written stays. An open slash menu keeps its ↑.
   */
  function onkeydowncapture(e: KeyboardEvent) {
    if (e.key !== 'ArrowUp' || e.isComposing) return;
    if (e.metaKey || e.ctrlKey || e.altKey || e.shiftKey) return;
    if (document.activeElement?.hasAttribute('aria-activedescendant')) return;
    if (text !== '' && !composer?.caretOnFirstLine()) return;
    e.preventDefault();
    e.stopPropagation();
    void focus.fromComposer();
  }
</script>

<!-- [scrollbar-gutter:stable] reserves the feed scroller's gutter, so the box lines up with the text column. -->
<div class="shrink-0 overflow-y-hidden px-(--pad) pb-(--pad) [scrollbar-gutter:stable] {cls}">
  <div class="page-column">
    <EntryComposer
      bind:this={composer}
      bind:text
      bind:error
      bind:focused
      bind:date={nav.composerDate}
      bind:attached
      today={nav.today}
      weekStart={nav.weekStart}
      spellcheck={editing.spellcheck}
      slashValues={editing.slashValues}
      commenting={todoOn ? commentMode : null}
      {onkeydowncapture}
      onescape={() => void leaveToFeed()}
      oncreate={(id) => (nav.composingId = id)}
      oninput={() => (editing.arrived = null)}
      onfocuschange={(f, ed) => {
        if (f) {
          editor = ed;
          editing.active = ed;
        } else if (editing.active === ed) editing.active = null;
      }}
      oncommented={(task) => (editing.commented = task.id)}
      onfinished={async (id, date) => {
        if (id) {
          editing.arrivedDate = date;
          editing.arrived = id;
        }
        await invalidateJournal();
        nav.composingId = null;
      }}
      onleave={async () => {
        await invalidateJournal();
        nav.composingId = null;
      }}
    />
  </div>
</div>

<UnsavedDialog
  open={commentQuestion.open}
  title="Post this comment?"
  body="The comment is not posted yet. Post it to its task, discard it, or keep editing."
  saveLabel="Post"
  cancelLabel="Keep editing"
  onsave={() => commentQuestion.answer('post')}
  ondiscard={() => commentQuestion.answer('discard')}
  oncancel={() => commentQuestion.answer('keep')}
/>
