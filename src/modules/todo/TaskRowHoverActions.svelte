<!--
  TaskRowHoverActions: the strip at the right of a TaskRow. On desktop it appears on hover or focus: the
  smart day (Today, or Tomorrow when it is due today), Quick edit, When… and Comment for an open Task,
  then ⋯ (the row's menu); a finished row has Comment and ⋯. On a phone only the List's name shows (the buttons are hidden; a long-press
  has the menu). `whenOpen` and `menuOpen` keep their button lit while their popup is open, and the
  buttons are bound out so the row can anchor its pickers to them.
-->
<script lang="ts">
  import Calendar from '~icons/lucide/calendar';
  import Ellipsis from '~icons/lucide/ellipsis';
  import MessageSquare from '~icons/lucide/message-square';
  import PencilLine from '~icons/lucide/pencil-line';
  import Sun from '~icons/lucide/sun';
  import Sunrise from '~icons/lucide/sunrise';
  import type { Task, TodoList } from '../../lib/ipc/bindings';
  import IconButton from '../../lib/ui/IconButton.svelte';
  import { viewport } from '../../lib/viewport.svelte';
  import ListGlyph from './ListGlyph.svelte';
  import { hoverActions } from './row-meta';
  import { quickEditing } from './quick-edit.svelte';
  import { dateTaskSmart } from './task-actions';
  import { taskSheet } from './task-sheet.svelte';

  interface Props {
    task: Task;
    isOpen: boolean;
    /** "Today" or "Tomorrow": what T does to this Task. */
    smartLabel: string;
    /** The Task's List, shown by name on a phone (views that mix Lists). */
    list: TodoList | null;
    /** Where Comment opens the Task from (see TaskRow's `via`). */
    via: 'list' | 'modal';
    whenOpen: boolean;
    menuOpen: boolean;
    onwhen: () => void;
    onmenu: (anchor: HTMLElement) => void;
    whenButton?: HTMLButtonElement | null;
    more?: HTMLButtonElement | null;
  }
  let {
    task,
    isOpen,
    smartLabel,
    list,
    via,
    whenOpen,
    menuOpen,
    onwhen,
    onmenu,
    whenButton = $bindable(null),
    more = $bindable(null),
  }: Props = $props();

  const actions = $derived(hoverActions(isOpen ? 'open' : task.state === 'wont' ? 'wont' : 'done'));
  // Desktop: bare ~20px icons, the grey square under the hovered one only.
  const hover =
    'opacity-0 group-hover:opacity-100 group-focus-within:opacity-100 focus-visible:opacity-100 phone:hidden -my-0.5 desktop:[&_svg]:size-5';
  // The strip covers the end of a long title with the surface's own colour, so it reads as no container.
  const surface = $derived(
    via === 'modal'
      ? 'desktop:group-hover:bg-pop desktop:group-focus-within:bg-pop'
      : 'desktop:group-hover:bg-bg desktop:group-focus-within:bg-bg',
  );
</script>

<div data-row-actions class="flex items-start gap-0.5 desktop:absolute desktop:top-2.25 desktop:right-0 desktop:gap-1 desktop:rounded-md {surface}">
  {#if list && viewport.isPhone}
    <span class="mt-px mr-1.5 flex max-w-36 items-center gap-1 truncate pt-px text-xs text-faint phone:max-w-24">
      <ListGlyph emoji={list.emoji} class="[&_span]:text-xs [&_svg]:size-3.5" />
      <span class="truncate">{list.name}</span>
    </span>
  {/if}
  {#if actions.includes('day')}
    <IconButton
      icon={smartLabel === 'Today' ? Sun : Sunrise}
      label={smartLabel}
      shortcut="T"
      size="sm"
      onclick={() => void dateTaskSmart(task)}
      class={hover}
    />
    <IconButton
      icon={PencilLine}
      label="Quick edit"
      shortcut="E"
      size="sm"
      onclick={() => quickEditing.start(task.id)}
      class={hover}
    />
    <IconButton
      bind:ref={whenButton}
      icon={Calendar}
      label="When…"
      shortcut="D"
      size="sm"
      onclick={onwhen}
      class="{hover} {whenOpen ? 'opacity-100' : ''}"
    />
  {/if}
  {#if actions.includes('comment')}
    <IconButton
      icon={MessageSquare}
      label="Comment"
      shortcut="C"
      size="sm"
      onclick={() => taskSheet.openToComment(task.id, via)}
      class={hover}
    />
  {/if}
  <IconButton
    bind:ref={more}
    icon={Ellipsis}
    label="Task actions"
    size="sm"
    onclick={() => more && onmenu(more)}
    class="{hover} {menuOpen ? 'opacity-100' : ''}"
  />
</div>
