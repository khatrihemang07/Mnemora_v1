<!--
  QuickAddHost: the floating Quick add, mounted by the shell for as long as Todo is on. Q opens it
  anywhere outside Todo's own pages (and inside Todo where the page has no "+ New task" row): the
  same capture box as the inline one, in a centred panel (on a phone, the docked QuickAddCard above the keyboard), adding to the
  Inbox unless the text says otherwise; Home's Add opens it due today. On desktop the Task is added and the box closes, and the
  toast names the Task and where it went (its day when it has one). On a phone the card stays open for the next one and only
  clears: no bar, toast or haptic. On a phone the + button opens it for the view
  on show (Today: due today, Upcoming: tomorrow, a List: in it). Esc closes it.
-->
<script lang="ts">
  import { viewport } from '../../lib/viewport.svelte';
  import Sheet from '../../lib/ui/Sheet.svelte';
  import { notify } from '../../lib/ui/toast';
  import CaptureBox from './CaptureBox.svelte';
  import QuickAddCard from './QuickAddCard.svelte';
  import { followCoreSettings } from './prefs.svelte';
  import { quickAdd } from './quick-add.svelte';
  import { todoClock } from './clock.svelte';
  import { landedIn } from './dates';
  import { quickAddedMessage } from './tasks';

  

  // The box reads the Week start and the recognition Preference, even outside Todo's pages.
  followCoreSettings();

  let guard = $state({ escape: false });
  let boxRef = $state<ReturnType<typeof CaptureBox> | null>(null);

</script>

{#snippet box(maxHeight: number | null, docked: boolean)}
  <CaptureBox
    bind:this={boxRef}
    class={docked ? 'px-3.5 pt-3 pb-3 text-md font-content' : 'bg-transparent shadow-none'}
    {docked}
    {maxHeight}
    leaveOnBlur={!docked}
    bind:guard
    date={quickAdd.date}
    listId={quickAdd.listId}
    quickAdded={quickAdd.tagged}
    placeholder={docked ? 'Task name' : quickAdd.date ? 'Quick add, due ' + (quickAdd.date === todoClock.today ? 'today' : 'tomorrow') : 'Quick add to Inbox'}
    onclose={() => quickAdd.close()}
    onadded={(task, where) => {
      // The phone's card stays open for the next Task and only clears; the desktop box closes and says where.
      if (docked) return;
      quickAdd.close();
      notify(quickAddedMessage(task.title, landedIn(task, where === 'Inbox' ? null : where, todoClock.today)));
    }}
  />
{/snippet}

{#if quickAdd.floating}
  {#if viewport.isPhone}
    <QuickAddCard
      onclose={() => quickAdd.close()}
      canClose={() => boxRef?.requestLeave() ?? true}
      pickerOpen={() => boxRef?.isPickerOpen() ?? false}
    >
      {#snippet children(maxHeight)}{@render box(maxHeight, true)}{/snippet}
    </QuickAddCard>
  {:else}
    <Sheet
      open
      centered
      bare
      title="Quick add"
      onclose={() => quickAdd.close()}
      guardEscape={() => guard.escape}
      canClose={() => boxRef?.requestLeave() ?? true}
    >
      {@render box(null, false)}
    </Sheet>
  {/if}
{/if}
