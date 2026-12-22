<!--
  QuickAddHost: the floating Quick add, mounted by the shell for as long as Todo is on. Q opens it
  anywhere (on a phone, inside Todo, the page's "+ New task" row opens instead): the
  same capture box as the inline one, in a card floating at the top of the column (`QuickAddFloat`; on a phone, the docked
  QuickAddCard above the keyboard), adding to the Inbox, or to the Todo view's place, unless the text says otherwise;
  Home's Add opens it due today. On Mac and web the Task is added and the card closes, and the
  toast names the Task and where it went (its day when it has one). On a phone the card stays open for the next one. When the page
  behind shows the new Task it scrolls to it and that is all; otherwise the card lifts and a bar
  under it says where the Task went, with Show (the Task sheet). On a phone the + button opens it for the view
  on show (Today: due today, Upcoming: tomorrow, a List: in it). Esc closes it.
-->
<script lang="ts">
  import { onMount } from 'svelte';
  import { quickAddRequests } from '../../lib/quick-add-request.svelte';
  import type { ModuleContext } from '../../lib/router';
  import { viewport } from '../../lib/viewport.svelte';
  import ModalLayer from '../../lib/ui/ModalLayer.svelte';
  import Sheet from '../../lib/ui/Sheet.svelte';
  import { notify } from '../../lib/ui/toast';
  import CaptureBox from './CaptureBox.svelte';
  import QuickAddCard from './QuickAddCard.svelte';
  import QuickAddFloat from './QuickAddFloat.svelte';
  import { followCoreSettings } from './prefs.svelte';
  import { quickAdd } from './quick-add.svelte';
  import { todoClock } from './clock.svelte';
  import { announceTaskAdded } from './task-actions';
  import { landedIn } from './dates';
  import { todoNav } from './nav.svelte';
  import { taskFocus } from './task-focus.svelte';
  import { type TodoView, visibleOn } from './views';
  import { addedToMessage, quickAddedMessage, quotedTitle } from './tasks';
  import { taskSheet } from './task-sheet.svelte';

  let { ctx }: { ctx: ModuleContext } = $props();

  // The box reads the Week start and the recognition Preference, even outside Todo's pages.
  followCoreSettings();

  // Another Module may ask for the box with text and a callback (the AI's "Make it a Task").
  onMount(() => {
    quickAddRequests.hosted = true;
    return () => {
      quickAddRequests.hosted = false;
    };
  });
  $effect(() => {
    if (!quickAddRequests.pending) return;
    const request = quickAddRequests.take();
    if (request) quickAdd.openWith(request);
  });

  let guard = $state({ escape: false });
  let boxRef = $state<ReturnType<typeof CaptureBox> | null>(null);
  let cardRef = $state<ReturnType<typeof QuickAddCard> | null>(null);

  /** Esc from a control of the card that is not the title field: asks about a draft first. */
  async function closeFloating() {
    if ((await boxRef?.requestLeave()) !== false) quickAdd.close();
  }

  /** Todo's page holds the Task sheet: from elsewhere it is navigated to. */
  function showTask(id: string) {
    if (ctx.isActive('/todo')) taskSheet.open(id);
    else ctx.navigate(`/todo?task=${encodeURIComponent(id)}`);
  }

  /** The List name in the "Task added" toast: show that List, from any page. */
  function showList(view: TodoView) {
    todoNav.go(view);
    if (!ctx.isActive('/todo')) ctx.navigate('/todo');
  }
</script>

{#snippet box(maxHeight: number | null, docked: boolean, floating = false)}
  <CaptureBox
    bind:this={boxRef}
    class={docked ? 'px-4 pt-[25px] pb-5 text-lead font-content' : floating ? '' : 'bg-transparent shadow-none'}
    {docked}
    {floating}
    {maxHeight}
    leaveOnBlur={!docked}
    bind:guard
    date={quickAdd.date}
    listId={quickAdd.listId}
    parentId={quickAdd.parent?.id ?? null}
    quickAdded={quickAdd.tagged}
    source={quickAdd.source}
    initialText={quickAdd.text}
    placeholder={quickAdd.parent ? `Sub-task of ${quotedTitle(quickAdd.parent.title)}` : 'Task name'}
    onclose={() => quickAdd.close()}
    onadded={(task, where) => {
      // Adding Sub-tasks: the box stays open for the next one, and the sheet behind lists this one.
      if (quickAdd.parent) return;
      // Opened by another Module: it says what happened; the box closes whatever the device.
      const requested = quickAdd.onadded;
      if (requested) {
        quickAdd.close();
        requested(task);
        return;
      }
      const place = landedIn(task, where === 'Inbox' ? null : where, todoClock.today);
      // The phone's card stays open for the next Task and says it itself; the desktop box closes.
      if (docked) {
        // The page behind shows the Task: scroll to it, no bar. Otherwise the bar says where it went.
        if (ctx.isActive('/todo') && visibleOn(todoNav.view, task, todoClock.today)) {
          taskFocus.reveal(task.id);
          return;
        }
        cardRef?.announce(addedToMessage(place), () => showTask(task.id));
        return;
      }
      quickAdd.close();
      if (viewport.isPhone) notify(quickAddedMessage(task.title, place));
      else announceTaskAdded(task, where, showTask, showList);
    }}
  />
{/snippet}

{#snippet card()}
  <QuickAddCard
    bind:this={cardRef}
    onclose={() => quickAdd.close()}
    canClose={() => boxRef?.requestLeave() ?? true}
    pickerOpen={() => boxRef?.isPickerOpen() ?? false}
  >
    {#snippet children(maxHeight)}{@render box(maxHeight, true)}{/snippet}
  </QuickAddCard>
{/snippet}

{#if quickAdd.floating}
  {#if viewport.isPhone}
    <!-- Adding Sub-tasks happens over the Task sheet, whose modal lock would leave the card dead: the card gets a layer of its own. -->
    {#if quickAdd.parent}
      <ModalLayer label="Add sub-task" onescape={() => void cardRef?.close()}>
        {@render card()}
      </ModalLayer>
    {:else}
      {@render card()}
    {/if}
  {:else if quickAdd.parent || quickAdd.overModal}
    <!-- Over the Task modal the card would be locked out: it gets the modal's own layer. -->
    <Sheet
      open
      centered
      bare
      title={quickAdd.parent ? 'Add sub-task' : 'Quick add'}
      onclose={() => quickAdd.close()}
      guardEscape={() => guard.escape}
      canClose={() => boxRef?.requestLeave() ?? true}
    >
      {@render box(null, false)}
    </Sheet>
  {:else}
    <QuickAddFloat onescape={() => void closeFloating()}>
      {@render box(null, false, true)}
    </QuickAddFloat>
  {/if}
{/if}
