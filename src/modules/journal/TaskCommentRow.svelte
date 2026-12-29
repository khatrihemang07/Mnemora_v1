<!--
  TaskCommentRow: a Task's Comment on a Journal day, among the Journal lines in the time it was
  written. It names the Task it is on and shows the Comment's files under it. Tapping it, or Enter
  after Tab (it is a button), opens that Task, where the Comment can be edited or deleted.
-->
<script lang="ts">
  import SquareCheckBig from '~icons/lucide/square-check-big';
  import type { CommentWithFiles } from '../../lib/ipc/bindings';
  import { useJournalSource } from '../../lib/router/journal-source';
  import type { TimeFormat } from '../../lib/time/format';
  import AttachmentStrip from '../../lib/ui/AttachmentStrip.svelte';
  import { writtenTime } from './dates';
  import { openComment } from './comment-open';

  let { item, timeFormat }: { item: CommentWithFiles; timeFormat: TimeFormat } = $props();

  const source = useJournalSource();
  const time = $derived(
    writtenTime(item.comment.created_at, -new Date(item.comment.created_at).getTimezoneOffset(), timeFormat),
  );
  const open = () =>
    openComment(source?.navigate ?? (() => {}), source?.comments ?? null, item.comment.task_id);
</script>

<div class="flex flex-col gap-1 py-2">
  <button type="button" class="flex min-w-0 flex-col gap-1 text-left" onclick={open}>
    <span class="flex min-w-0 items-center gap-1.5 text-sm font-medium break-words">
      <SquareCheckBig class="size-3.5 shrink-0" aria-hidden="true" />
      <span class="min-w-0 break-words">{item.task_title}</span>
      <time class="shrink-0 text-xs tabular-nums opacity-70">{time}</time>
    </span>
    {#if item.comment.body}
      <span class="whitespace-pre-wrap break-words">{item.comment.body}</span>
    {/if}
  </button>
  {#if item.attachments.length > 0}
    <AttachmentStrip ownerKind="comment" ownerId={item.comment.id} items={item.attachments} inline />
  {/if}
</div>
