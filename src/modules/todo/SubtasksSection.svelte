<!--
  SubtasksSection: a Task's Sub-tasks in its sheet (ADR 0029). A heading "Sub-tasks 1/3" with a + and a
  chevron that folds the list, then the direct Sub-tasks as rows (a checkbox, the title, its date):
  ticking one is the same as on a list, and tapping the title opens that Sub-task's own sheet. With
  none, the section is one "+ Add sub-task" row. The + and the row add: on a desktop the capture box opens
  in the flow under the rows (so the ones just added stay in view), on a phone the Quick add card opens
  set to this Task (`quickAdd.openSubtask`). Either stays open for the next one; Esc or Back closes it. On a phone the section is a card of
  the sheet's stack; on a desktop it sits between the notes and the comments.
-->
<script lang="ts">
  import { createQuery } from '@tanstack/svelte-query';
  import { tick } from 'svelte';
  import ChevronDown from '~icons/lucide/chevron-down';
  import ChevronUp from '~icons/lucide/chevron-up';
  import Plus from '~icons/lucide/plus';
  import type { Task } from '../../lib/ipc/bindings';
  import IconButton from '../../lib/ui/IconButton.svelte';
  import MarkdownInline from '../../lib/ui/MarkdownInline.svelte';
  import TaskCheckbox from '../../lib/ui/TaskCheckbox.svelte';
  import { viewport } from '../../lib/viewport.svelte';
  import CaptureBox from './CaptureBox.svelte';
  import { todoClock } from './clock.svelte';
  import { WHEN_TONE_TEXT, whenLook } from './dates';
  import { plainTitle } from './notes';
  import { quickAdd } from './quick-add.svelte';
  import { childrenQuery } from './queries';
  import { tickTask, untickTask } from './task-actions';
  import { taskSheet } from './task-sheet.svelte';
  import { priorityTone } from './tasks';

  let { parent }: { parent: Pick<Task, 'id' | 'title'> } = $props();

  const kids = createQuery(() => childrenQuery(parent.id));
  const rows = $derived(kids.data ?? []);
  const done = $derived(rows.filter((t) => t.state !== 'open').length);
  let folded = $state(false);

  const phone = $derived(viewport.isPhone);
  /** The desktop's capture box, open in the section. */
  let adding = $state(false);
  const add = () => {
    if (phone) quickAdd.openSubtask({ id: parent.id, title: parent.title });
    else {
      folded = false;
      adding = true;
    }
  };
  /** Esc closes the box and nothing else; focus is not handed to a button, whose tooltip would take the next Esc. */
  const closeBox = () => void tick().then(() => (adding = false));
  const toneOf = (t: Task) =>
    t.state === 'open' && t.priority < 4
      ? priorityTone(t.priority)
      : t.state === 'open' && t.due_date !== null && t.due_date < todoClock.today
        ? 'overdue'
        : 'plain';
</script>

{#if rows.length === 0 && !adding}
  {#if !kids.isPending}
    <button
      type="button"
      onclick={add}
      class="flex w-full cursor-pointer items-center gap-2 text-left text-muted transition-colors duration-(--dur) ease-out hover:text-ink
        {phone ? 'min-h-13 rounded-md border border-line bg-surface-2 px-4 text-md shadow-card active:bg-active' : 'min-h-8 text-sm'}"
    >
      <Plus class={phone ? 'size-5' : 'size-4'} />Add sub-task
    </button>
  {/if}
{:else}
  <section
    aria-label="Sub-tasks"
    class={phone ? 'rounded-md border border-line bg-surface-2 py-1 shadow-card' : 'flex flex-col'}
  >
    <div class="flex items-center gap-1 {phone ? 'min-h-12 pr-1 pl-4' : 'min-h-8'}">
      <button
        type="button"
        aria-expanded={!folded}
        onclick={() => (folded = !folded)}
        class="flex min-h-8 flex-1 cursor-pointer items-center gap-2 text-left font-medium text-ink {phone ? 'text-md' : 'text-sm'}"
      >
        <span class="font-content">Sub-tasks</span>
        {#if rows.length > 0}<span class="font-normal text-muted tabular-nums">{done}/{rows.length}</span>{/if}
        <span class="flex-1"></span>
        {#if folded}<ChevronDown class="mr-1 size-4 text-muted" />{:else}<ChevronUp class="mr-1 size-4 text-muted" />{/if}
      </button>
      <IconButton icon={Plus} label="Add sub-task" size={phone ? 'md' : 'sm'} onclick={add} />
    </div>
    {#if !folded}
      <ul class="flex flex-col">
        {#each rows as t (t.id)}
          {@const look = t.due_date ? whenLook(t.due_date, todoClock.today) : null}
          <li class="flex items-start gap-2.5 {phone ? 'min-h-12 px-4 py-2' : 'py-1'}">
            <TaskCheckbox
              checked={t.state !== 'open'}
              wont={t.state === 'wont'}
              label={t.state === 'open' ? `Complete ${plainTitle(t.title)}` : `Reopen ${plainTitle(t.title)}`}
              tone={toneOf(t)}
              onchange={() => void (t.state === 'open' ? tickTask(t) : untickTask(t))}
              class="mt-px"
            />
            <button
              type="button"
              aria-label="Open {plainTitle(t.title)}"
              onclick={() => taskSheet.open(t.id)}
              class="flex min-w-0 flex-1 cursor-pointer items-baseline gap-2 text-left"
            >
              <span
                class="min-w-0 flex-1 font-content leading-[1.45] [overflow-wrap:anywhere] {t.state === 'open'
                  ? ''
                  : t.state === 'wont'
                    ? 'text-faint line-through'
                    : 'text-muted line-through'}"
              >
                <MarkdownInline source={t.title} />
              </span>
              {#if look && t.state === 'open'}
                <span class="shrink-0 text-xs {look.tone === 'far' ? 'text-faint' : WHEN_TONE_TEXT[look.tone]}">{look.label}</span>
              {/if}
            </button>
          </li>
        {/each}
      </ul>
    {/if}
    {#if adding}
      <CaptureBox
        class="-mx-0.5 my-1"
        placeholder="Sub-task of “{plainTitle(parent.title)}”"
        parentId={parent.id}
        onclose={closeBox}
      />
    {/if}
  </section>
{/if}
