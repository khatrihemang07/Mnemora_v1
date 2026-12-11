<!--
  TaskSheet: the open Task in a centred sheet (a bottom sheet on a phone), at `/todo?task=‹id›`.
  Esc, a click outside, ✕ and ⌘↵ close it; Android Back too, each asking first when the title is
  being edited with changes. On a phone it opens at part height and snaps to full (see Sheet's
  `snap`); the Edit task view forces it full. The sheet's life is the Task's id in the URL; the body
  below is remounted per Task, so each opening starts a new editing session.
-->
<script lang="ts">
  import Sheet from '../../lib/ui/Sheet.svelte';
  import TaskSheetBody from './TaskSheetBody.svelte';
  import { taskSheet } from './task-sheet.svelte';

  let { id }: { id: string } = $props();

  let body = $state<ReturnType<typeof TaskSheetBody> | null>(null);
  let expanded = $state(false);
  // The Edit task view is up: the sheet stays full until it is left.
  let editing = $state(false);
</script>

<Sheet
  open
  title="Task"
  centered
  bare
  snap
  bind:expanded
  lockFull={editing}
  autoFocus={false}
  canClose={() => body?.requestLeave() ?? true}
  guardEscape={() => body?.escapeEdit() ?? false}
  onclose={() => taskSheet.close()}
>
  {#key id}
    <TaskSheetBody bind:this={body} {id} setFull={(full) => (editing = expanded = full)} />
  {/key}
</Sheet>
