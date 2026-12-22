<!--
  TaskModalPanel: the desktop Task modal's side panel: List · Date · Priority, a semibold label over a
  13px value with its icon (the List's glyph, a calendar in the date's colour, a flag), a hairline under
  every field. An unset Date is its label and a "+" alone. The field whose picker is open (`active`)
  wears an accent tint with a ⌄ (List, Priority) or an × that clears the date. List opens the List
  picker, or sits plain and locked for a Sub-task, whose List follows its parent's (ADR 0029). The
  values come from `panelRows`; the buttons are bound so the pickers hang off their row.
-->
<script lang="ts">
  import Calendar from '~icons/lucide/calendar';
  import ChevronDown from '~icons/lucide/chevron-down';
  import Flag from '~icons/lucide/flag';
  import Inbox from '~icons/lucide/inbox';
  import Lock from '~icons/lucide/lock';
  import Plus from '~icons/lucide/plus';
  import Repeat from '~icons/lucide/repeat';
  import X from '~icons/lucide/x';
  import { WHEN_TONE_TEXT } from './dates';
  import ListGlyph from './ListGlyph.svelte';
  import type { PanelField, PanelRows } from './task-modal';

  interface Props {
    rows: PanelRows;
    /** The Task's List, or null for the Inbox. */
    list: { emoji: string | null } | null;
    /** Only an open Task can change its date or Priority. */
    editable: boolean;
    /** The field whose picker is open. */
    active: PanelField | null;
    listRef?: HTMLButtonElement | null;
    dateRef?: HTMLButtonElement | null;
    priorityRef?: HTMLButtonElement | null;
    onlist: () => void;
    ondate: () => void;
    /** The × of the open Date field. */
    ondateclear: () => void;
    onpriority: () => void;
  }
  let {
    rows,
    list,
    editable,
    active,
    listRef = $bindable(null),
    dateRef = $bindable(null),
    priorityRef = $bindable(null),
    onlist,
    ondate,
    ondateclear,
    onpriority,
  }: Props = $props();

  const PRIORITY_TEXT = ['text-danger', 'text-warning', 'text-accent', 'text-faint'];
  const section = 'flex flex-col gap-1 border-b border-hairline py-2.5';
  const label = 'text-[0.8125rem] font-semibold text-ink';
  const value =
    'flex min-h-8 w-[calc(100%+1rem)] items-center gap-2 rounded-sm px-2 -mx-2 text-left text-[0.8125rem] text-ink transition-colors duration-(--dur) ease-out';
  const press = 'cursor-pointer disabled:cursor-default disabled:opacity-60';
  const look = (field: PanelField) =>
    active === field ? `${press} bg-accent-soft` : `${press} hover:bg-hover disabled:hover:bg-transparent`;
</script>

<div class="flex flex-col">
  <section class="{section} pt-0">
    <h3 class={label}>List</h3>
    {#if rows.list.locked}
      <div class="{value} text-muted" title="Sub-tasks stay in their parent's List">
        {#if list}<ListGlyph emoji={list.emoji} class="[&_span]:text-sm [&_svg]:size-3.5" />{:else}<Inbox class="size-3.5 shrink-0" />{/if}
        <span class="min-w-0 flex-1 truncate">{rows.list.name}</span>
        <Lock class="size-3.5 shrink-0 text-faint" aria-label="Locked: Sub-tasks stay in their parent's List" />
      </div>
    {:else}
      <button
        bind:this={listRef}
        type="button"
        aria-label="List: {rows.list.name}. Change"
        aria-haspopup="dialog"
        onclick={onlist}
        class="{value} {look('list')}"
      >
        {#if list}<ListGlyph emoji={list.emoji} class="[&_span]:text-sm [&_svg]:size-3.5" />{:else}<Inbox class="size-3.5 shrink-0 text-muted" />{/if}
        <span class="min-w-0 flex-1 truncate">{rows.list.name}</span>
        {#if active === 'list'}<ChevronDown class="size-3.5 shrink-0 text-muted" />{/if}
      </button>
    {/if}
  </section>

  <section class={section}>
    {#if !rows.date.empty}<h3 class={label}>Date</h3>{/if}
    <div class="relative">
      <button
        bind:this={dateRef}
        type="button"
        disabled={!editable}
        aria-label="Date: {rows.date.empty ? 'none' : rows.date.text}{rows.date.repeating ? ', repeats' : ''}. Change"
        aria-haspopup="dialog"
        onclick={ondate}
        class="{value} {look('date')} {active === 'date' && !rows.date.empty ? 'pr-8' : ''}"
      >
        {#if rows.date.empty}
          <span class="flex-1 {label}">Date</span>
          <Plus class="size-4 shrink-0 text-muted" />
        {:else}
          <Calendar class="size-3.5 shrink-0 {WHEN_TONE_TEXT[rows.date.tone]}" />
          <span class="min-w-0 flex-1 truncate {rows.date.tone === 'overdue' ? 'text-danger' : ''}">{rows.date.text}</span>
          {#if rows.date.repeating}<Repeat class="size-3.5 shrink-0 text-muted" aria-label="Repeats" />{/if}
        {/if}
      </button>
      {#if active === 'date' && !rows.date.empty}
        <!-- On pointer down: the press also dismisses the picker, which would take this button away
             before a click arrived. -->
        <button
          type="button"
          aria-label="Clear date"
          onpointerdown={(e) => {
            e.preventDefault();
            ondateclear();
          }}
          onclick={(e) => e.detail === 0 && ondateclear()}
          class="absolute top-1/2 right-0 grid size-6 -translate-y-1/2 cursor-pointer place-items-center rounded-sm text-muted hover:text-ink"
        >
          <X class="size-3.5" />
        </button>
      {/if}
    </div>
  </section>

  <section class={section}>
    <h3 class={label}>Priority</h3>
    <button
      bind:this={priorityRef}
      type="button"
      disabled={!editable}
      aria-label="Priority: {rows.priority.text}. Change"
      aria-haspopup="menu"
      onclick={onpriority}
      class="{value} {look('priority')}"
    >
      <!-- Lucide sets fill="none" on the path itself, so the fill must target the path. -->
      <Flag class="size-3.5 shrink-0 {rows.priority.muted ? '' : '[&_path]:[fill:currentColor]'} {PRIORITY_TEXT[rows.priority.level - 1] ?? ''}" />
      <span class="min-w-0 flex-1">{rows.priority.text}</span>
      {#if active === 'priority'}<ChevronDown class="size-3.5 shrink-0 text-muted" />{/if}
    </button>
  </section>
</div>
