<!--
  ListsSheet: the phone's ☰ sheet. All and Done, then every List with its emoji and open count,
  then "New list", which turns into a name field (Enter creates the List and opens it). The row of
  the view on show is ticked. Picking a row opens that view and closes the sheet. Long-pressing a
  List opens its menu (Rename in place, Emoji… in a bottom sheet, Delete list…), the phone's
  right-click; the Inbox, All and Done have none. ⋯ on the Lists heading sorts the Lists, as the
  desktop's Lists menu does (both share `ListEditing`, `ListEditingHost` and `ListSortButton`).
-->
<script lang="ts">
  import { flushSync, tick } from 'svelte';
  import { createQuery } from '@tanstack/svelte-query';
  import Check from '~icons/lucide/check';
  import ListPlus from '~icons/lucide/list-plus';
  import type { ListEntry } from '../../lib/ipc/bindings';
  import { lightTick } from '../../lib/haptic';
  import { LongPress } from '../../lib/long-press';
  import Sheet from '../../lib/ui/Sheet.svelte';
  import ListGlyph from './ListGlyph.svelte';
  import { createListAndOpen } from './list-actions';
  import { ListEditing } from './list-editing.svelte';
  import ListEditingHost from './ListEditingHost.svelte';
  import ListSortButton from './ListSortButton.svelte';
  import ListNameField from './ListNameField.svelte';
  import { todoNav } from './nav.svelte';
  import { listsQuery } from './queries';
  import { VIEW_ICONS } from './view-icons';
  import { listView, sameView, smartView, type TodoView } from './views';

  let { open = $bindable() }: { open: boolean } = $props();

  const sidebar = createQuery(() => ({ ...listsQuery(), enabled: open }));
  const lists = $derived(sidebar.data?.lists ?? []);
  const sortedBy = $derived(sidebar.data?.lists_sort ?? 'manual');

  let creating = $state(false);
  $effect(() => {
    if (!open) creating = false;
  });

  function go(view: TodoView) {
    todoNav.go(view);
    open = false;
  }

  async function create(name: string) {
    await createListAndOpen(name);
    open = false;
  }

  // The List menu, rename, emoji and delete: one List at a time.
  const editing = new ListEditing({
    onrenameshown: () => {
      // Inside the tap's own event, so the keyboard comes up on a touch screen.
      flushSync();
      document.querySelector<HTMLInputElement>('input[aria-label="List name"]')?.select();
    },
    // The Dialog sits at the sheet's own level and would open behind it: close the sheet first.
    beforeDelete: () => (open = false),
    onrenamed: () => {
      // Touch: no visible focus ring should land on the sheet's ✕ afterwards.
      void tick().then(() => (document.activeElement as HTMLElement | null)?.blur());
    },
  });

  function pressList(entry: ListEntry) {
    return new LongPress({
      onpress: (x, y) => {
        lightTick();
        editing.openMenu(entry, x, y);
      },
    });
  }
  const presses = new Map<string, LongPress>();
  const pressOf = (entry: ListEntry) => {
    let p = presses.get(entry.list.id);
    if (!p) presses.set(entry.list.id, (p = pressList(entry)));
    return p;
  };

  const row =
    'flex h-12 w-full cursor-pointer items-center gap-3 font-content rounded-sm px-3 text-left text-ink transition-colors duration-(--dur) ease-out hover:bg-hover active:bg-hover';
</script>

<Sheet {open} title="Views and Lists" onclose={() => (open = false)} closable>
  <div class="flex flex-col" role="listbox" aria-label="Views and Lists">
    {#each ['all', 'done'] as const as id (id)}
      {@const Icon = VIEW_ICONS[id]}
      <button
        type="button"
        role="option"
        aria-selected={sameView(todoNav.view, smartView(id))}
        onclick={() => go(smartView(id))}
        class={row}
      >
        <span class="grid size-6 shrink-0 place-items-center text-muted"><Icon class="size-5" /></span>
        <span class="flex-1">{id === 'all' ? 'All' : 'Done'}</span>
        {#if sameView(todoNav.view, smartView(id))}<Check class="size-4 text-hue-todo" />{/if}
      </button>
    {/each}

    <div class="flex items-center justify-between pt-1 pr-1 pl-3">
      <span class="text-xs font-medium text-faint">Lists</span>
      <ListSortButton {sortedBy} canDrag={false} />
    </div>
    {#each lists as entry (entry.list.id)}
      {#if editing.renaming === entry.list.id}
        <div class="flex min-h-12 items-start gap-3 rounded-sm bg-surface px-3 py-2.5">
          <span class="grid size-6 shrink-0 place-items-center"><ListGlyph emoji={entry.list.emoji} /></span>
          <ListNameField
            class="flex-1"
            label="List name"
            value={entry.list.name}
            onsubmit={(name) => editing.rename(entry.list.id, name)}
            oncancel={() => (editing.renaming = null)}
          />
        </div>
      {:else}
      <button
        type="button"
        role="option"
        aria-selected={sameView(todoNav.view, listView(entry.list.id))}
        onclick={() => (pressOf(entry).fired ? (pressOf(entry).fired = false) : go(listView(entry.list.id)))}
        onpointerdown={(e) => e.pointerType !== 'mouse' && pressOf(entry).start(e.clientX, e.clientY)}
        onpointermove={(e) => pressOf(entry).move(e.clientX, e.clientY)}
        onpointerup={() => pressOf(entry).cancel()}
        onpointercancel={() => pressOf(entry).cancel()}
        oncontextmenu={(e) => {
          e.preventDefault();
          editing.openMenu(entry, e.clientX, e.clientY);
        }}
        class="{row} select-none [-webkit-touch-callout:none]"
      >
        <span class="grid size-6 shrink-0 place-items-center"><ListGlyph emoji={entry.list.emoji} class="[&_span]:text-lg [&_svg]:size-5" /></span>
        <span class="min-w-0 flex-1 truncate">{entry.list.name}</span>
        {#if sameView(todoNav.view, listView(entry.list.id))}
          <Check class="size-4 text-hue-todo" />
        {:else if entry.open_count > 0}
          <span class="text-xs text-faint tabular-nums">{entry.open_count}</span>
        {/if}
      </button>
      {/if}
    {/each}

    {#if creating}
      <div class="flex min-h-12 items-start gap-3 rounded-sm bg-surface px-3 py-2.5">
        <span class="grid size-6 shrink-0 place-items-center"><ListGlyph emoji={null} /></span>
        <ListNameField
          class="flex-1"
          label="New list name"
          placeholder="List name"
          onsubmit={create}
          oncancel={() => (creating = false)}
        />
      </div>
    {:else}
      <button type="button" onclick={() => (creating = true)} class="{row} text-hue-todo">
        <span class="grid size-6 shrink-0 place-items-center"><ListPlus class="size-5" /></span>
        <span class="flex-1 font-medium">New list</span>
      </button>
    {/if}
  </div>
</Sheet>

<ListEditingHost {editing} {lists} />
