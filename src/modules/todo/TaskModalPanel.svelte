<!--
  TaskModalPanel: the desktop Task modal's side panel, three labelled rows with hairlines between them:
  List (glyph and name; opens the List picker, or sits plain and locked for a Sub-task, whose List
  follows its parent's, ADR 0029), Date (the full When with its tone colour, "+" at the right when
  unset; opens the When picker) and Priority (a flag and P1 to P4, P4 muted; opens the Priority
  menu). The values come from `panelRows`; the buttons are bound so the pickers hang off their row.
-->
<script lang="ts">
  import Flag from '~icons/lucide/flag';
  import Inbox from '~icons/lucide/inbox';
  import Lock from '~icons/lucide/lock';
  import Plus from '~icons/lucide/plus';
  import Repeat from '~icons/lucide/repeat';
  import { WHEN_TONE_TEXT } from './dates';
  import ListGlyph from './ListGlyph.svelte';
  import type { PanelRows } from './task-modal';

  interface Props {
    rows: PanelRows;
    /** The Task's List, or null for the Inbox. */
    list: { emoji: string | null } | null;
    /** Only an open Task can change its date or Priority. */
    editable: boolean;
    listRef?: HTMLButtonElement | null;
    dateRef?: HTMLButtonElement | null;
    priorityRef?: HTMLButtonElement | null;
    onlist: () => void;
    ondate: () => void;
    onpriority: () => void;
  }
  let {
    rows,
    list,
    editable,
    listRef = $bindable(null),
    dateRef = $bindable(null),
    priorityRef = $bindable(null),
    onlist,
    ondate,
    onpriority,
  }: Props = $props();

  const PRIORITY_TEXT = ['text-danger', 'text-warning', 'text-accent', 'text-faint'];
  const label = 'text-xs font-medium text-muted';
  const value =
    'flex min-h-8 w-full items-center gap-2 rounded-sm px-1.5 -mx-1.5 text-left text-sm text-ink transition-colors duration-(--dur) ease-out';
  const press = 'cursor-pointer hover:bg-hover disabled:cursor-default disabled:opacity-60 disabled:hover:bg-transparent';
</script>

<div class="flex flex-col">
  <section class="flex flex-col gap-1 border-b border-line pb-3">
    <h3 class={label}>List</h3>
    {#if rows.list.locked}
      <div class="{value} text-muted" title="Sub-tasks stay in their parent's List">
        {#if list}<ListGlyph emoji={list.emoji} class="[&_span]:text-sm [&_svg]:size-3.5" />{:else}<Inbox class="size-3.5 shrink-0" />{/if}
        <span class="min-w-0 flex-1 truncate font-content">{rows.list.name}</span>
        <Lock class="size-3.5 shrink-0 text-faint" aria-label="Locked: Sub-tasks stay in their parent's List" />
      </div>
    {:else}
      <button
        bind:this={listRef}
        type="button"
        aria-label="List: {rows.list.name}. Change"
        aria-haspopup="dialog"
        onclick={onlist}
        class="{value} {press}"
      >
        {#if list}<ListGlyph emoji={list.emoji} class="[&_span]:text-sm [&_svg]:size-3.5" />{:else}<Inbox class="size-3.5 shrink-0 text-muted" />{/if}
        <span class="min-w-0 flex-1 truncate font-content">{rows.list.name}</span>
      </button>
    {/if}
  </section>

  <section class="flex flex-col gap-1 border-b border-line py-3">
    <h3 class={label}>Date</h3>
    <button
      bind:this={dateRef}
      type="button"
      disabled={!editable}
      aria-label="Date: {rows.date.empty ? 'none' : rows.date.text}{rows.date.repeating ? ', repeats' : ''}. Change"
      aria-haspopup="dialog"
      onclick={ondate}
      class="{value} {press}"
    >
      {#if rows.date.empty}
        <span class="flex-1 text-muted">No date</span>
        <Plus class="size-4 shrink-0 text-muted" />
      {:else}
        <span class="min-w-0 flex-1 truncate font-content {WHEN_TONE_TEXT[rows.date.tone]}">{rows.date.text}</span>
        {#if rows.date.repeating}<Repeat class="size-3.5 shrink-0 text-muted" aria-label="Repeats" />{/if}
      {/if}
    </button>
  </section>

  <section class="flex flex-col gap-1 pt-3">
    <h3 class={label}>Priority</h3>
    <button
      bind:this={priorityRef}
      type="button"
      disabled={!editable}
      aria-label="Priority: {rows.priority.text}. Change"
      aria-haspopup="menu"
      onclick={onpriority}
      class="{value} {press} {rows.priority.muted ? 'text-muted' : ''}"
    >
      <!-- Lucide sets fill="none" on the path itself, so the fill must target the path. -->
      <Flag class="size-3.5 shrink-0 {rows.priority.muted ? '' : '[&_path]:[fill:currentColor]'} {PRIORITY_TEXT[rows.priority.level - 1] ?? ''}" />
      <span class="min-w-0 flex-1">{rows.priority.text}</span>
    </button>
  </section>
</div>
