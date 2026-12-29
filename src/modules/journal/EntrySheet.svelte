<!--
  EntrySheet: "New entry", a Quick add for the Journal. A centred panel (a bottom sheet on a phone)
  holding the same EntryComposer as the Journal's dock, its date chip on Today. ✓, Enter or ⌘/Ctrl+Enter
  closes it and the toast says where the Entry went ("Entry added to Today") with Open, which shows
  it in the Journal. Esc or a click outside also saves and closes with the same toast; empty text
  adds nothing (and no toast). If a save fails the sheet stays open with the text and the banner. Entries added
  here carry no source tag (Activity shows none).
  While Todo is on, the sheet has the same task button and "/" menu item as the Journal's box: a picked
  Task makes it a comment instead. Posting closes it with "Comment added to" the Task and Open. Esc or a
  click outside with a Task picked posts nothing: it asks to post, discard or keep editing, or, with
  nothing written or attached, just closes and drops the pick.
-->
<script lang="ts">
  import { createQuery } from '@tanstack/svelte-query';
  import { onDestroy } from 'svelte';
  import type { ModuleContext } from '../../lib/router';
  import { useJournalSource } from '../../lib/router/journal-source';
  import { draftStorage } from '../../lib/kept-drafts';
  import { readCore } from '../../lib/settings/core';
  import { settingsQuery } from '../../lib/settings/queries';
  import { useSpellcheck } from '../../lib/settings/spellcheck';
  import { clock } from '../../lib/time/clock.svelte';
  import Sheet from '../../lib/ui/Sheet.svelte';
  import { notifyAction } from '../../lib/ui/toast';
  import UnsavedDialog from '../../lib/ui/UnsavedDialog.svelte';
  import { entryAddedMessage, localDateString } from './dates';
  import { type CommentTarget, commentAddedMessage, commentDrafts, dismissPlan } from './comment-mode';
  import { CommentLeaveQuestion, CommentMode } from './comment-mode.svelte';
  import { openComment } from './comment-open';
  import EntryComposer from './EntryComposer.svelte';
  import { requestReveal } from './launcher.svelte';
  import { newEntry } from './new-entry.svelte';
  import { invalidateJournal } from './queries';
  import { slashValues } from '../../lib/time/slash-values';

  let { ctx }: { ctx: ModuleContext } = $props();

  const settings = createQuery(() => settingsQuery);
  const spellcheck = useSpellcheck();
  const core = $derived(readCore(settings.data?.values));
  // Subscribed here, not in an effect, so `clock.now` is fresh before `today` is first read.
  onDestroy(clock.subscribe());
  const today = $derived(localDateString(clock.now));

  const source = useJournalSource();
  /** Todo's comments are offered only while Todo is on: the shell gives its contribution then. */
  const todoOn = $derived(source?.comments != null);
  const commentMode = new CommentMode(() => source?.comments ?? null, commentDrafts(draftStorage));
  const commentQuestion = new CommentLeaveQuestion();

  let composer = $state<ReturnType<typeof EntryComposer> | null>(null);
  let text = $state('');
  let attached = $state(false);
  let date = $state<string | null>(null);
  let dateOpen = $state(false);
  let closing = false;

  // Todo switched off while the box is aimed: the comment waits in its draft (as the Journal's box
  // does), and the box shows Journal lines again with no text that could become one.
  $effect(() => {
    if (todoOn || !commentMode.commenting) return;
    commentMode.park();
    text = '';
  });

  async function finished(id: string | null, on: string) {
    newEntry.close();
    await invalidateJournal();
    if (id) {
      notifyAction(entryAddedMessage(on, today), 'Open', () => {
        requestReveal(on, id);
        ctx.navigate('/journal');
      });
    }
  }

  /** A comment was posted from the box: the sheet closes and the toast opens its Task. */
  async function commented(task: CommentTarget) {
    newEntry.close();
    await invalidateJournal();
    notifyAction(commentAddedMessage(task.title), 'Open', () => {
      if (source) openComment(source.navigate, source.comments, task.id);
    });
  }

  /**
   * Esc or a click outside. With no Task picked it saves what is written, then closes (it stays open
   * if the save fails). With a Task picked it posts nothing: it asks first, or, with nothing written
   * or attached, closes and drops the pick.
   */
  async function dismiss() {
    if (closing) return;
    closing = true;
    try {
      const plan = dismissPlan(commentMode.target, text, attached);
      if (plan === 'finish') {
        await composer?.finish(false);
      } else if (plan === 'forget') {
        commentMode.cancel();
        newEntry.close();
      } else {
        const answer = await commentQuestion.ask();
        if (answer === 'post') await composer?.sendComment();
        else if (answer === 'discard') {
          composer?.discardComment();
          newEntry.close();
        }
      }
    } finally {
      closing = false;
    }
  }
</script>

<Sheet
  open
  centered
  title="New entry"
  autoFocus={false}
  onclose={() => void dismiss()}
  guardEscape={() => dateOpen}
>
  <EntryComposer
    bind:this={composer}
    bind:text
    bind:attached
    bind:date
    bind:dateOpen
    {today}
    weekStart={core.weekStart}
    spellcheck={spellcheck.on}
    slashValues={() => slashValues(new Date(), core.dateFormat, core.timeFormat)}
    commenting={todoOn ? commentMode : null}
    autofocus
    refocus={false}
    onescape={() => void dismiss()}
    onfinished={finished}
    oncommented={(task) => void commented(task)}
  />
</Sheet>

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
