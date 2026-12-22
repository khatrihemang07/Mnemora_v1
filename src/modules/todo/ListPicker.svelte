<!--
  ListPicker: choose where a Task goes: the Inbox, then every List with its emoji. On desktop a
  popover next to `anchor`: a "Type a List name" search, the Inbox, a "Lists" heading and the Lists;
  ↑ ↓ move, ↵ picks, Esc closes. A bottom Sheet on a phone (with `phoneMenu`, the capture box, a PhoneMenu above
  the chip, keeping the keyboard). `current` is the List the Task is in now
  (null is the Inbox), marked with a tick. `onpick` gets the List, or null for the Inbox.
-->
<script lang="ts">
  import { createQuery } from '@tanstack/svelte-query';
  import { tick, untrack } from 'svelte';
  import Check from '~icons/lucide/check';
  import type { TodoList } from '../../lib/ipc/bindings';
  import PhoneMenu from '../../lib/ui/PhoneMenu.svelte';
  import PhoneMenuRow from '../../lib/ui/PhoneMenuRow.svelte';
  import Popover from '../../lib/ui/Popover.svelte';
  import Sheet from '../../lib/ui/Sheet.svelte';
  import { viewport } from '../../lib/viewport.svelte';
  import ListGlyph from './ListGlyph.svelte';
  import { pickerRows } from './lists';
  import { listsQuery } from './queries';
  import { VIEW_ICONS } from './view-icons';

  interface Props {
    open: boolean;
    anchor: HTMLElement | null;
    current: string | null;
    onpick: (list: TodoList | null) => void;
    title?: string;
    /** On a phone, a menu above the chip instead of the sheet. */
    phoneMenu?: boolean;
    /** The phone menu hangs above this element's top edge (the Quick add card). */
    over?: HTMLElement | null;
  }
  let {
    open = $bindable(),
    anchor,
    current,
    onpick,
    title = 'Move to list',
    phoneMenu = false,
    over = null,
  }: Props = $props();

  const sidebar = createQuery(() => ({ ...listsQuery(), enabled: open }));
  const Inbox = VIEW_ICONS.inbox;

  function pick(list: TodoList | null) {
    open = false;
    onpick(list);
  }

  // --- Desktop: search and keys ------------------------------------------------------------------
  let query = $state('');
  let active = $state(0);
  let results = $state<HTMLElement | null>(null);
  const lists = $derived((sidebar.data?.lists ?? []).map((e) => e.list));
  const matches = $derived(pickerRows(query, lists));
  const inboxShown = $derived(matches[0] === null);
  // Each opening starts with nothing typed, on the List the Task is in.
  $effect(() => {
    if (!open) return;
    untrack(() => {
      query = '';
      active = Math.max(0, matches.findIndex((l) => (l?.id ?? null) === current));
    });
  });

  async function onkeydown(e: KeyboardEvent) {
    if (e.isComposing) return;
    if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
      e.preventDefault();
      const step = e.key === 'ArrowDown' ? 1 : -1;
      active = Math.min(matches.length - 1, Math.max(0, active + step));
      await tick();
      results?.querySelector(`#list-pick-${active}`)?.scrollIntoView({ block: 'nearest' });
    } else if (e.key === 'Enter') {
      e.preventDefault();
      const chosen = matches[active];
      if (chosen !== undefined) pick(chosen);
    }
  }

  const row =
    'flex h-9 w-full cursor-pointer items-center gap-2.5 rounded-sm px-2.5 text-left text-sm text-ink transition-colors duration-(--dur) ease-out hover:bg-hover desktop:h-8';
</script>

{#snippet body()}
  <div class="flex min-w-48 flex-col" role="listbox" aria-label={title}>
    <button type="button" role="option" aria-selected={current === null} onclick={() => pick(null)} class={row}>
      <span class="grid size-[1.15rem] shrink-0 place-items-center text-muted"><Inbox class="size-4" /></span>
      <span class="flex-1">Inbox</span>
      {#if current === null}<Check class="size-4 text-accent" />{/if}
    </button>
    {#each sidebar.data?.lists ?? [] as entry (entry.list.id)}
      <button
        type="button"
        role="option"
        aria-selected={current === entry.list.id}
        onclick={() => pick(entry.list)}
        class={row}
      >
        <ListGlyph emoji={entry.list.emoji} />
        <span class="min-w-0 flex-1 truncate">{entry.list.name}</span>
        {#if current === entry.list.id}<Check class="size-4 text-accent" />{/if}
      </button>
    {/each}
  </div>
{/snippet}

{#snippet deskRow(list: TodoList | null, i: number)}
  <button
    id="list-pick-{i}"
    type="button"
    role="option"
    tabindex="-1"
    aria-selected={current === (list?.id ?? null)}
    onpointermove={() => (active = i)}
    onclick={() => pick(list)}
    class="flex h-8 w-full shrink-0 cursor-pointer items-center gap-2.5 rounded-sm px-2.5 text-left text-[0.8125rem] text-ink {active === i ? 'bg-hover' : ''}"
  >
    {#if list}
      <ListGlyph emoji={list.emoji} />
    {:else}
      <span class="grid size-[1.15rem] shrink-0 place-items-center text-muted"><Inbox class="size-4" /></span>
    {/if}
    <span class="min-w-0 flex-1 truncate">{list?.name ?? 'Inbox'}</span>
    {#if current === (list?.id ?? null)}<Check class="size-4 shrink-0 text-accent" />{/if}
  </button>
{/snippet}

{#snippet menuRow(list: TodoList | null)}
  <PhoneMenuRow checked={current === (list?.id ?? null)} tick="text-accent" onclick={() => pick(list)}>
    {#if list}
      <ListGlyph emoji={list.emoji} />
    {:else}
      <span class="grid size-[1.15rem] shrink-0 place-items-center text-muted"><Inbox class="size-4" /></span>
    {/if}
    <span class="min-w-0 flex-1 truncate">{list?.name ?? 'Inbox'}</span>
  </PhoneMenuRow>
{/snippet}

{#if viewport.isPhone && phoneMenu}
  <PhoneMenu bind:open {anchor} {over} label={title}>
    {@render menuRow(null)}
    {#each sidebar.data?.lists ?? [] as entry (entry.list.id)}
      {@render menuRow(entry.list)}
    {/each}
  </PhoneMenu>
{:else if viewport.isPhone}
  <Sheet {open} {title} onclose={() => (open = false)} closable>{@render body()}</Sheet>
{:else}
  <Popover bind:open {anchor} label={title} bare focus="[data-list-search]">
    <div class="flex w-60 flex-col">
      <input
        data-list-search
        data-bare
        type="text"
        bind:value={query}
        oninput={() => (active = 0)}
        {onkeydown}
        role="combobox"
        aria-label="Type a List name"
        aria-expanded="true"
        aria-controls="list-picks"
        aria-activedescendant={matches.length > 0 ? `list-pick-${active}` : undefined}
        placeholder="Type a List name"
        autocomplete="off"
        spellcheck="false"
        class="selectable border-b border-hairline bg-transparent px-3 py-2 text-[0.8125rem] text-ink outline-none placeholder:text-faint"
      />
      <div
        bind:this={results}
        id="list-picks"
        role="listbox"
        aria-label={title}
        class="flex max-h-[min(50vh,20rem)] flex-col overflow-y-auto p-1.25 [scrollbar-gutter:stable]"
      >
        {#if inboxShown}{@render deskRow(null, 0)}{/if}
        {#if matches.length > (inboxShown ? 1 : 0)}
          <div role="presentation" class="px-2.5 pt-2 pb-1 text-xs font-semibold text-muted">Lists</div>
        {/if}
        {#each matches as list, i (list?.id ?? 'inbox')}
          {#if list}{@render deskRow(list, i)}{/if}
        {/each}
        {#if matches.length === 0}
          <p class="px-2.5 py-1.5 text-xs text-faint">No List by that name</p>
        {/if}
      </div>
    </div>
  </Popover>
{/if}
