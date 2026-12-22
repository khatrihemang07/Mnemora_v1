<!--
  NewTaskRow: "+ New task" (on desktop "+ Add task") at the end of the list. Click (or Enter) turns it into the capture box in
  place; Enter adds the Task and keeps the box open for the next, Esc or clicking away closes it
  (what was typed is dropped). With a `listId` the Task is added to that List instead of the Inbox;
  with a `date` it is due that day (Today and each Upcoming day add this way). `label` renames the
  row. On desktop the box
  is the bordered composer (CaptureBox `composer`); the phone keeps its own look. On desktop it is 13px with a plain grey +, or an accent ⊕ under a list that has Tasks, and its words turn accent on hover.
  With a `parentId` it
  adds Sub-tasks (the Task modal's "+ Add sub-task"): `listId` is the parent's List, shown on a locked chip,
  and `onadded` hears each Task added (the box stays open for the next). Under the open Sub-task composer
  a faint "⊕ Add sub-task" line puts the cursor back in it. `onescape` is told the last Task added when
  Esc or × closes the box, and returns true if it moved the focus itself. The box reads dates, Lists, Priorities and Repeats out of what is typed (see CaptureBox). Q
  and the top bar's "New task" open the first of these rows on the page.
-->
<script lang="ts">
  import { tick } from 'svelte';
  import CirclePlus from '~icons/lucide/circle-plus';
  import Plus from '~icons/lucide/plus';
  import type { Task } from '../../lib/ipc/bindings';
  import { viewport } from '../../lib/viewport.svelte';
  import CaptureBox from './CaptureBox.svelte';
  import { addRowLabel } from './row-meta';

  interface Props {
    listId?: string | null;
    /** `YYYY-MM-DD`: the day a Task added here is due. */
    date?: string | null;
    label?: string;
    /** The row ends a list that has Tasks: on desktop its + is an accent ⊕, else a plain grey +. */
    hasTasks?: boolean;
    /** Adds Sub-tasks of this Task (desktop): the List chip is locked to `listId`. */
    parentId?: string | null;
    /** A Task was added (the box stays open); `where` names its List, or the Inbox. */
    onadded?: (task: Task, where: string) => void;
    onescape?: (lastAdded: string | null) => boolean;
  }
  let {
    listId = null,
    date = null,
    label = 'New task',
    hasTasks = false,
    parentId = null,
    onadded,
    onescape,
  }: Props = $props();

  let open = $state(false);
  const phone = $derived(viewport.isPhone);
  let opener = $state<HTMLButtonElement | null>(null);
  let box = $state<HTMLElement | null>(null);

  // On desktop the composer is taller than the row it replaces (chips, buttons): keep all of it on
  // screen, now and as it grows (a Notes field, a chip row wrapping).
  $effect(() => {
    if (!open || !box || phone) return;
    const el = box;
    const reveal = () => el.scrollIntoView({ block: 'nearest' });
    reveal();
    const ro = new ResizeObserver(reveal);
    ro.observe(el);
    // A Task just added is drawn above the box and pushes it down without resizing it: what holds
    // the list grows, and the box is followed while it is being typed in.
    const around = el.closest('.page-column, section');
    const grown = new ResizeObserver(() => el.contains(document.activeElement) && reveal());
    if (around) grown.observe(around);
    return () => {
      ro.disconnect();
      grown.disconnect();
    };
  });

  /** The last Task added since the box opened. */
  let lastAdded: string | null = null;
  function start() {
    lastAdded = null;
    open = true;
  }
  const added = $derived(
    onadded &&
      ((task: Task, where: string) => {
        lastAdded = task.id;
        onadded(task, where);
      }),
  );

  function close(returnFocus: boolean) {
    open = false;
    if (returnFocus && !onescape?.(lastAdded)) void tick().then(() => opener?.focus());
  }
</script>

{#if open}
  <div bind:this={box} class="scroll-mb-3">
    <CaptureBox
      class="-mx-0.5 my-1.5 phone:mx-0"
      variant={phone ? 'box' : 'composer'}
      placeholder={phone ? 'New task' : 'Task name'}
      {listId}
      {date}
      {parentId}
      listLocked={parentId !== null}
      onadded={added}
      onclose={(reason) => close(reason === 'escape')}
    />
    {#if parentId !== null && !phone}
      <!-- A sign that more can follow, for the pointer only: the composer above is the keyboard's way. -->
      <button
        type="button"
        tabindex="-1"
        aria-hidden="true"
        onpointerdown={(e) => e.preventDefault()}
        onmousedown={(e) => e.preventDefault()}
        onclick={() => box?.querySelector('textarea')?.focus()}
        class="grid w-full cursor-text grid-cols-[26px_1fr] items-center gap-x-2 py-1 text-left text-[0.8125rem] text-faint opacity-50"
      >
        <CirclePlus class="size-4.5 justify-self-center text-accent" />
        <span>{label}</span>
      </button>
    {/if}
  </div>
{:else}
  <button
    bind:this={opener}
    type="button"
    data-new-task
    onclick={start}
    class="grid w-full cursor-text grid-cols-[26px_1fr] items-center gap-x-2 rounded-sm px-2 py-1.75 text-left text-faint
      transition-colors duration-(--dur) ease-out hover:bg-hover hover:text-muted phone:grid-cols-[30px_1fr] phone:px-1.5 phone:py-2.5
      desktop:px-0 desktop:py-2 desktop:text-[0.8125rem] desktop:hover:bg-transparent desktop:hover:text-accent"
  >
    <span class="grid size-4 place-items-center justify-self-center desktop:size-4.5">
      {#if hasTasks && !phone}
        <CirclePlus class="size-4.5 text-accent" />
      {:else}
        <Plus class="size-4 desktop:text-faint" />
      {/if}
    </span>
    <span>{addRowLabel(label, phone)}</span>
  </button>
{/if}
