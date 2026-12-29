<!--
  PageSection: one dated Page in the feed: its PageHeading (pinned by the feed while you read the
  Page) and its Journal lines and Task Comments in the time each was written, separated by hairlines.
  Today's Page, when empty, says the composer below is ready.
-->
<script lang="ts">
  import type { CommentWithFiles, Page } from '../../lib/ipc/bindings';
  import type { TimeFormat } from '../../lib/time/format';
  import EmptyLine from '../../lib/ui/EmptyLine.svelte';
  import { dayRows } from './feed';
  import EntryRow from './EntryRow.svelte';
  import PageHeading from './PageHeading.svelte';
  import TaskCommentRow from './TaskCommentRow.svelte';

  let {
    page,
    comments,
    today,
    timeFormat,
    summary,
  }: {
    page: Page;
    comments: CommentWithFiles[];
    today: string;
    timeFormat: TimeFormat;
    summary: boolean;
  } = $props();
  const rows = $derived(dayRows(page, comments));
</script>

<section>
  <PageHeading {page} {today} {summary} />
  {#if rows.length === 0}
    <EmptyLine>Nothing yet today. The box below is ready.</EmptyLine>
  {:else}
    <div>
      {#each rows as row (row.kind === 'entry' ? row.entry.id : row.comment.comment.id)}
        {#if row.kind === 'entry'}
          <EntryRow entry={row.entry} {timeFormat} />
        {:else}
          <TaskCommentRow item={row.comment} {timeFormat} />
        {/if}
      {/each}
    </div>
  {/if}
</section>
