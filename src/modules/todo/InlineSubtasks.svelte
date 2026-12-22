<!--
  InlineSubtasks: all the Sub-tasks of a Task, whatever their dates, as rows under it in Today and
  Upcoming on desktop (the parent's › chip), each with a grey tint under the pointer. The same query as the Task sheet's `SubtasksSection`.
  Dates always show, since a Sub-task need not share its parent's day. A Sub-task may also be listed on its own day: that is intended. Closed ones stay, struck through.
-->
<script lang="ts">
  import { createQuery } from '@tanstack/svelte-query';
  import { childrenQuery } from './queries';
  import { tickTask, untickTask } from './task-actions';
  import TaskRow from './TaskRow.svelte';

  let { parentId }: { parentId: string } = $props();

  const kids = createQuery(() => childrenQuery(parentId));
</script>

{#each kids.data ?? [] as task (task.id)}
  <div class="ml-(--indent-step) rounded-sm hover:bg-hover">
    <TaskRow {task} ontick={tickTask} onuntick={untickTask} dateView inline nested />
  </div>
{/each}
