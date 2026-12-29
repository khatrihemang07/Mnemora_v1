<!--
  TaskCommentRow: a Task's Comment on a Journal day, among the Journal lines in the time it was
  written. It is laid out as a line is (the time in the same margin, the text rendered Markdown in the
  same type, the files as a strip under it), with the Task's sign and name small in the Todo colour
  above the text. Tapping it (not a link or a file), or Enter after Tab, opens that Task, where the
  Comment can be edited or deleted.
-->
<script lang="ts">
  import SquareCheckBig from '~icons/lucide/square-check-big';
  import type { CommentWithFiles } from '../../lib/ipc/bindings';
  import { useJournalSource } from '../../lib/router/journal-source';
  import type { TimeFormat } from '../../lib/time/format';
  import AttachmentStrip from '../../lib/ui/AttachmentStrip.svelte';
  import ListRow from '../../lib/ui/ListRow.svelte';
  import MarkdownView from '../../lib/ui/MarkdownView.svelte';
  import { openComment } from './comment-open';
  import { writtenTime } from './dates';
  import { useEditing } from './editing.svelte';

  let { item, timeFormat }: { item: CommentWithFiles; timeFormat: TimeFormat } = $props();

  const source = useJournalSource();
  const editing = useEditing();
  const time = $derived(
    writtenTime(item.comment.created_at, -new Date(item.comment.created_at).getTimezoneOffset(), timeFormat),
  );
  const open = () =>
    openComment(source?.navigate ?? (() => {}), source?.comments ?? null, item.comment.task_id);

  /** Links, checkboxes and files keep their own click; so does selecting text with the mouse. */
  function onclick(e: MouseEvent) {
    if ((e.target as Element).closest('a, button, [role="checkbox"], [data-attachments]')) return;
    if (window.getSelection()?.toString()) return;
    open();
  }

  function onkeydown(e: KeyboardEvent) {
    if (e.key !== 'Enter' || e.target !== e.currentTarget) return;
    e.preventDefault();
    open();
  }
</script>

<ListRow
  as="article"
  tabindex={0}
  aria-label="Comment on {item.task_title} at {time}. Opens the task"
  class="grid scroll-mt-20 scroll-mb-8 cursor-pointer gap-0.5 desktop:grid-cols-[4rem_1fr] desktop:gap-x-3.5
    {editing.id === null ? '' : 'opacity-35'}"
  data-comment-id={item.comment.id}
  {onclick}
  {onkeydown}
>
  <time class="text-xs text-faint tabular-nums desktop:pt-[3px]">{time}</time>
  <div class="min-w-0">
    <p class="flex min-w-0 items-start gap-1.5 text-xs font-medium text-hue-todo">
      <SquareCheckBig class="mt-px size-3.5 shrink-0" aria-hidden="true" />
      <span class="min-w-0 [overflow-wrap:anywhere]">{item.task_title}</span>
    </p>
    {#if item.comment.body}
      <MarkdownView source={item.comment.body} class="break-words" />
    {/if}
    {#if item.attachments.length > 0}
      <AttachmentStrip ownerKind="comment" ownerId={item.comment.id} items={item.attachments} class="mt-2" />
    {/if}
  </div>
</ListRow>
