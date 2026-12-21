<!--
  NewTaskRow: "+ New task" (on desktop "+ Add task") at the end of the list. Click (or Enter) turns it into the capture box in
  place; Enter adds the Task and keeps the box open for the next, Esc or clicking away closes it
  (what was typed is dropped). With a `listId` the Task is added to that List instead of the Inbox;
  with a `date` it is due that day (Today and each Upcoming day add this way). `label` renames the
  row. On desktop the row is muted with a filled accent circle behind the + on hover, and the box
  is the bordered composer (CaptureBox `composer`); the phone keeps its own look. With a `parentId` it
  adds Sub-tasks (the Task modal's "+ Add sub-task"): `listId` is the parent's List, shown on a locked chip,
  and `onadded` hears each Task added (the box stays open for the next). The box reads dates, Lists, Priorities and Repeats out of what is typed (see CaptureBox). Q
  and the top bar's "New task" open the first of these rows on the page.
-->
<script lang="ts">
  import { tick } from 'svelte';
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
    /** Adds Sub-tasks of this Task (desktop): the List chip is locked to `listId`. */
    parentId?: string | null;
    /** A Task was added (the box stays open); `where` names its List, or the Inbox. */
    onadded?: (task: Task, where: string) => void;
  }
  let { listId = null, date = null, label = 'New task', parentId = null, onadded }: Props = $props();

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
    return () => ro.disconnect();
  });

  function close(returnFocus: boolean) {
    open = false;
    if (returnFocus) void tick().then(() => opener?.focus());
  }
</script>

{#if open}
  <div bind:this={box} class="scroll-mb-3">
    <CaptureBox
      class="-mx-0.5 my-1.5 phone:mx-0"
      composer={!phone}
      placeholder={phone ? 'New task' : 'Task name'}
      {listId}
      {date}
      {parentId}
      listLocked={parentId !== null}
      {onadded}
      onclose={(reason) => close(reason === 'escape')}
    />
  </div>
{:else}
  <button
    bind:this={opener}
    type="button"
    data-new-task
    onclick={() => (open = true)}
    class="group grid w-full cursor-text grid-cols-[26px_1fr] items-center gap-x-2 rounded-sm px-2 py-[7px] text-left text-faint
      transition-colors duration-(--dur) ease-out hover:bg-hover hover:text-muted phone:grid-cols-[30px_1fr] phone:px-1.5 phone:py-2.5
      desktop:hover:bg-transparent desktop:hover:text-ink"
  >
    <span
      class="grid size-4 place-items-center justify-self-center rounded-full transition-colors duration-(--dur) ease-out
        desktop:size-[18px] desktop:group-hover:bg-accent desktop:group-hover:text-on-accent"
    >
      <Plus class="size-4 desktop:size-3.5" />
    </span>
    <span>{addRowLabel(label, phone)}</span>
  </button>
{/if}
