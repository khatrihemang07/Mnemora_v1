<!--
  TaskSheet: the open Task in a centred sheet (a bottom sheet on a phone), at `/todo?task=‹id›`. On a desktop
  the sheet is the fixed-size Task modal (TaskModal).
  Esc, a click outside, ✕ and ⌘↵ close it; Android Back too, each asking first when the title is
  being edited with changes. On a phone it opens at 64% of the screen and can be pulled to full (see
  Sheet's `openHeight`); the Edit task view pins it full (`pinFull`). Its compact bar (`cap`, the Task's
  checkbox, title and ⋯ once the title has scrolled off) and the pinned "Add a comment" box (`footer`)
  are drawn here from what the body reports. The sheet's life is the Task's id in the URL; the body
  below is remounted per Task, so each opening starts a new editing session.
-->
<script lang="ts">
  import { viewport } from '../../lib/viewport.svelte';
  import Sheet from '../../lib/ui/Sheet.svelte';
  import TaskCap from './TaskCap.svelte';
  import TaskSheetBody from './TaskSheetBody.svelte';
  import { taskFocus } from './task-focus.svelte';
  import { taskSheet } from './task-sheet.svelte';

  let { id }: { id: string } = $props();

  let body = $state<ReturnType<typeof TaskSheetBody> | null>(null);
  // The Edit task view is up: the sheet stays full until it is left.
  let editing = $state(false);

  // Also covers a sheet opened by a link or reload, which no `open()` saw.
  $effect(() => {
    taskSheet.lastId = id;
  });

  // Closing puts the Focus ring on the Task the sheet ended on (⌘↑ ⌘↓ may have stepped away from the
  // one opened), when its row is on the page. A phone has no focus to return.
  function restoreFocus() {
    const last = taskSheet.lastId;
    if (viewport.isPhone || last === null) return;
    if (document.querySelector(`[data-task-row="${CSS.escape(last)}"]`)) taskFocus.focus(last);
  }
</script>

{#snippet cap()}
  {@const bar = body?.bar()}
  {#if bar}<TaskCap {...bar} />{/if}
{/snippet}

<!-- A pill, not a field: tapping it opens the Comments sheet with the cursor in the composer. -->
{#snippet footer()}
  <div
    class="relative bg-pop px-2 pt-0.5 pb-3.5 before:pointer-events-none before:absolute before:inset-x-0 before:-top-4 before:h-4
      before:bg-linear-to-b before:from-transparent before:to-pop before:content-['']"
  >
    <button
      type="button"
      onclick={() => body?.addComment()}
      class="flex min-h-14 w-full cursor-pointer items-center rounded-full bg-active px-6 text-left text-md text-muted
        transition-transform duration-(--dur) ease-out active:scale-[0.98]"
    >
      Add a comment
    </button>
  </div>
{/snippet}

<Sheet
  open
  title="Task"
  centered
  bare
  fixedSize={!viewport.isPhone}
  openHeight={0.64}
  pinFull={editing}
  stretch
  cap={viewport.isPhone && !editing ? cap : undefined}
  footer={viewport.isPhone && !editing ? footer : undefined}
  autoFocus={false}
  {restoreFocus}
  canClose={() => body?.requestLeave() ?? true}
  guardEscape={() => body?.escapeEdit() ?? false}
  onclose={() => taskSheet.close()}
>
  {#key id}
    <TaskSheetBody bind:this={body} {id} setFull={(full) => (editing = full)} />
  {/key}
</Sheet>
