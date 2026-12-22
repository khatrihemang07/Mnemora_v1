<!--
  NotesFiles: a Task's notes with their files. The notes editor (the `children`) sits inside, so a
  paste or a drop of files anywhere in the notes attaches them; the paperclip does the same. Notes
  have no Send: a file is attached as soon as it has been read, and shows in the strip under the
  notes (tap opens it, long-press or right-click for Copy, Share or Show in Finder, Save to…,
  Remove with Undo). A file that cannot be added stays as a chip with its reason until ✕.
-->
<script lang="ts">
  import type { Snippet } from 'svelte';
  import { notifyError } from '../../lib/ui/toast';
  import { takesFiles } from '../../lib/attachments/dnd';
  import { PendingFiles as PendingState } from '../../lib/attachments/pending.svelte';
  import { IpcError } from '../../lib/ipc/unwrap';
  import AttachButton from '../../lib/ui/AttachButton.svelte';
  import AttachmentStrip from '../../lib/ui/AttachmentStrip.svelte';
  import PendingFiles from '../../lib/ui/PendingFiles.svelte';
  import { invalidateTodo, changeNotesFiles } from './queries';

  interface Props {
    taskId: string;
    /** Show the paperclip (the read-only card on the phone shows the strip alone). */
    attach?: boolean;
    /** Where the paperclip sits; by default at the end of the strip's row. */
    attachClass?: string;
    children?: Snippet;
    class?: string;
  }
  let { taskId, attach = true, attachClass = 'ml-auto', children, class: cls = '' }: Props = $props();

  const pending = new PendingState();
  let committing = false;

  // Files are read into the store as they arrive; once none is still being read they attach
  // together. A failed attach marks those chips as errors (✕ to dismiss, add the file again to
  // retry), so they leave `ready` and this effect does not run them again by itself.
  $effect(() => {
    if (committing || pending.busy) return;
    const batch = pending.readyItems;
    if (batch.length === 0) return;
    const keys = batch.map((i) => i.key);
    committing = true;
    void changeNotesFiles(
      taskId,
      batch.flatMap((i) => (i.staged ? [i.staged] : [])),
      [],
    )
      .then(() => {
        for (const key of keys) pending.remove(key);
      })
      .catch((e) => {
        const message = e instanceof IpcError ? e.message : "Couldn't attach the file";
        pending.fail(keys, message);
        notifyError(message);
      })
      .finally(() => {
        committing = false;
        void invalidateTodo();
      });
  });
</script>

<div use:takesFiles={() => pending} class="data-dropping:outline-2 data-dropping:outline-accent {cls}">
  {@render children?.()}
  <PendingFiles {pending} class="mt-2" />
  <div class="flex items-start gap-1">
    <AttachmentStrip ownerKind="task_notes" ownerId={taskId} class="mt-2 min-w-0 flex-1" />
    {#if attach}<AttachButton {pending} size="sm" class={attachClass} />{/if}
  </div>
</div>
