<!--
  DeleteTreeDialog: "Delete “Trip” and 4 sub-tasks?". Deleting a Task that has Sub-tasks takes them
  with it (ADR 0029), so it asks first and names the count; Undo in the toast brings the whole tree
  back. Todo's page mounts it once; `deletePrompt` says which Task is being deleted.
-->
<script lang="ts">
  import Button from '../../lib/ui/Button.svelte';
  import Dialog from '../../lib/ui/Dialog.svelte';
  import { deletePrompt } from './delete-prompt.svelte';
  import { plainTitle } from './notes';
  import { subtaskCount } from './tasks';

  const task = $derived(deletePrompt.task);
  // Kept while the Dialog fades, so its words do not change as it closes.
  let shown = $state.raw(deletePrompt.task);
  let count = $state(0);
  $effect(() => {
    if (task) {
      shown = task;
      count = deletePrompt.subtasks;
    }
  });
</script>

<Dialog
  open={task !== null}
  overSheet
  title={shown ? `Delete “${plainTitle(shown.title)}” and ${subtaskCount(count)}?` : ''}
  description="Its sub-tasks are deleted with it. Undo brings them all back."
  onclose={() => deletePrompt.answer(false)}
>
  {#snippet actions()}
    <Button onclick={() => deletePrompt.answer(false)}>Cancel</Button>
    <Button variant="danger" onclick={() => deletePrompt.answer(true)}>Delete</Button>
  {/snippet}
</Dialog>
