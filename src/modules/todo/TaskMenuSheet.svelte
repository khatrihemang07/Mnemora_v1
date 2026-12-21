<!--
  TaskMenuSheet: the phone Task sheet's ⋯ menu (from the header's ⋯ and the compact bar's), a bottom
  sheet with no cards: "Created 11 Dec, 12:31" in muted text, then full-width groups separated by
  hairlines, each row about 56px with an outline icon: Edit task; for a repeating Task a bold
  "Repeating task" group (Complete this one, Skip to ‹date›, Stop repeating); Won't do; Copy link to
  task; Move to… (the List picker); View history (a History sheet over this one: Created, Done and what happened); then, after a
  divider, "Delete task" in danger. It opens as tall as its content (at most 62%) and never rises past
  it. Every row closes the sheet first, then does what the host passes in.
-->
<script lang="ts">
  import type { Component } from 'svelte';
  import Ban from '~icons/lucide/ban';
  import CircleCheck from '~icons/lucide/circle-check';
  import FolderInput from '~icons/lucide/folder-input';
  import History from '~icons/lucide/history';
  import Link from '~icons/lucide/link';
  import Pencil from '~icons/lucide/pencil';
  import Repeat from '~icons/lucide/repeat';
  import SkipForward from '~icons/lucide/skip-forward';
  import Trash2 from '~icons/lucide/trash-2';
  import Sheet from '../../lib/ui/Sheet.svelte';
  import SheetHeading from '../../lib/ui/SheetHeading.svelte';
  import HistorySection from './HistorySection.svelte';
  import { type MenuActionId, taskMenuGroups } from './task-modal';

  interface Props {
    open: boolean;
    taskId: string;
    /** "11 Dec, 12:31". */
    created: string;
    /** "Done Today 09:12" or "Won’t do …", for a closed Task. */
    done: string | null;
    /** Only an open Task can be won't-do'd, completed or skipped. */
    isOpen: boolean;
    /** The repeating Task's next date as text ("Fri 18 Dec"), or null for a Task that does not repeat. */
    skipTo: string | null;
    repeating: boolean;
    onclose: () => void;
    onedit: () => void;
    onmove: () => void;
    /** A Sub-task follows its parent's List, so it has no Move to…. */
    subtask?: boolean;
    oncompleteone: () => void;
    onskip: () => void;
    onstop: () => void;
    onwont: () => void;
    oncopy: () => void;
    ondelete: () => void;
  }
  let {
    open,
    taskId,
    created,
    done,
    isOpen,
    skipTo,
    repeating,
    onclose,
    onedit,
    onmove,
    subtask = false,
    oncompleteone,
    onskip,
    onstop,
    onwont,
    oncopy,
    ondelete,
  }: Props = $props();

  let historyOpen = $state(false);

  /** Closes the menu, then runs the action. */
  const run = (action: () => void) => () => {
    onclose();
    action();
  };

  const groups = $derived(taskMenuGroups({ isOpen, repeating, skipTo, subtask }, 'phone'));
  const ICONS: Record<MenuActionId, Component<{ class?: string }>> = {
    edit: Pencil,
    move: FolderInput,
    'complete-one': CircleCheck,
    skip: SkipForward,
    stop: Repeat,
    wont: Ban,
    copy: Link,
    history: History,
    delete: Trash2,
  };
  const actions = $derived<Record<MenuActionId, () => void>>({
    edit: run(onedit),
    move: run(onmove),
    'complete-one': run(oncompleteone),
    skip: run(onskip),
    stop: run(onstop),
    wont: run(onwont),
    copy: run(oncopy),
    history: () => (historyOpen = true),
    delete: run(ondelete),
  });

  const row =
    'flex min-h-14 w-full cursor-pointer items-center gap-5 px-5 text-left text-md text-ink transition-colors duration-(--dur) ease-out active:bg-active';
  const icon = 'size-6 shrink-0 text-muted';
  const group = 'border-t border-line';
</script>

<Sheet {open} title="Task menu" bare {onclose}>
  <div class="pt-5 pb-2">
    <p class="px-5 pt-3 pb-4 text-sm text-muted">Created {created}</p>
    {#each groups as g (g.items[0]?.id)}
      <div class={group}>
        {#if g.heading}
          <p class="flex min-h-12 items-center px-5 pt-2 text-base font-bold text-ink">{g.heading}</p>
        {/if}
        {#each g.items as item (item.id)}
          {@const Icon = ICONS[item.id]}
          <button type="button" onclick={actions[item.id]} class={item.danger ? row.replace('text-ink', 'text-danger') : row}>
            <Icon class={item.danger ? 'size-6 shrink-0' : icon} /><span>{item.label}</span>
          </button>
        {/each}
      </div>
    {/each}
  </div>
</Sheet>

<Sheet open={historyOpen} title="History" bare onclose={() => (historyOpen = false)}>
  <div class="px-3 pt-5 pb-4">
    <SheetHeading>History</SheetHeading>
    <div class="flex flex-col gap-3 px-2 pt-1 text-base text-muted">
      <p>Created {created}</p>
      {#if done}<p>{done}</p>{/if}
      <HistorySection {taskId} plain />
    </div>
  </div>
</Sheet>
