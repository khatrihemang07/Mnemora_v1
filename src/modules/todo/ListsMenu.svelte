<!--
  ListsMenu: the "Lists ▾" button on the desktop bar and the menu it opens. The button names the
  List that is open ("🏠 Home ▾") and wears the active tint then; otherwise it reads "Lists". The
  menu has a "Lists" heading with ⋯ (the Lists sort), every List with its emoji and open count,
  and "+ New list", which turns into a name field (Enter creates the List and opens it). With the
  Manual sort a List drags to a new place. Right-click a List for Rename, Emoji… and Delete list….
  While a Task is dragged, resting on the button for 500ms opens the menu, and each List takes a
  dropped Task (`data-drop-nav`); the menu closes again when the drag ends.
-->
<script lang="ts">
  import { createQuery } from '@tanstack/svelte-query';
  import { tick } from 'svelte';
  import ChevronDown from '~icons/lucide/chevron-down';
  import ListPlus from '~icons/lucide/list-plus';
  import { focusAfterRender } from '../../lib/focus-after-render';
  import { lightTick } from '../../lib/haptic';
  import { LongPress } from '../../lib/long-press';
  import { rovingIndex } from '../../lib/roving';
  import { isRowMenuKey, reorderKey } from '../../lib/row-keys';
  import { DRAG_HOVER_OPEN_MS, setTimer } from '../../lib/timing';
  import Popover from '../../lib/ui/Popover.svelte';
  import { notify } from '../../lib/ui/toast';
  import DragLayer from './DragLayer.svelte';
  import { stepNeighbours } from './drag-math';
  import { drag } from './drag.svelte';
  import ListEditingHost from './ListEditingHost.svelte';
  import { createListAndOpen, placeList } from './list-actions';
  import { ListEditing } from './list-editing.svelte';
  import ListGlyph from './ListGlyph.svelte';
  import ListNameField from './ListNameField.svelte';
  import ListSortButton from './ListSortButton.svelte';
  import { todoNav } from './nav.svelte';
  import { listsQuery } from './queries';
  import { listsMenuState, listView, sameView } from './views';

  const sidebar = createQuery(() => listsQuery());
  const lists = $derived(sidebar.data?.lists ?? []);
  const sortedBy = $derived(sidebar.data?.lists_sort ?? 'manual');
  const shown = $derived(
    listsMenuState(
      todoNav.view,
      lists.map((e) => e.list),
    ),
  );

  let open = $state(false);
  let anchor = $state<HTMLButtonElement | null>(null);
  let creating = $state(false);
  let plus = $state<HTMLButtonElement | null>(null);
  const rows = $state<Record<string, HTMLButtonElement | null>>({});

  const editing = new ListEditing({
    // The Dialog is its own layer; the menu is out of the way before it asks.
    beforeDelete: () => (open = false),
  });

  $effect(() => {
    if (!open) {
      creating = false;
      editing.renaming = null;
    }
  });

  // A Task held over the button opens the menu, so a List can take the drop; it closes with the drag.
  let openedByDrag = $state(false);
  $effect(() => {
    if (drag.hover !== 'lists' || open) return;
    return setTimer(() => {
      openedByDrag = true;
      open = true;
    }, DRAG_HOVER_OPEN_MS);
  });
  $effect(() => {
    if (!open) openedByDrag = false;
    else if (openedByDrag && !drag.active) {
      openedByDrag = false;
      open = false;
    }
  });

  function go(id: string) {
    todoNav.go(listView(id));
    open = false;
  }

  async function create(name: string) {
    await createListAndOpen(name);
    creating = false;
    open = false;
  }

  // A finger or pen held on a List opens its menu, as in the phone's sheet; a mouse right-clicks.
  const presses = new Map<string, LongPress>();
  const pressOf = (entry: (typeof lists)[number]) => {
    let p = presses.get(entry.list.id);
    if (!p) {
      p = new LongPress({
        onpress: (x, y) => {
          lightTick();
          editing.openMenu(entry, x, y, rows[entry.list.id]);
        },
      });
      presses.set(entry.list.id, p);
    }
    return p;
  };
  const touchLike = (e: PointerEvent) => e.pointerType === 'touch' || e.pointerType === 'pen';

  /** Moves a List one place and gives its row the focus again once the menu has redrawn it. */
  async function moveList(id: string, dir: -1 | 1) {
    const to = stepNeighbours(
      lists.map((e) => e.list.id),
      id,
      dir,
    );
    if (!to) return;
    await placeList(id, to.before, to.after);
    await focusAfterRender(() => rows[id]?.focus({ preventScroll: true }));
  }

  // Arrow keys walk the menu's own buttons (the sort ⋯, each List, + New list); they never reach the page.
  let panel = $state<HTMLElement | null>(null);
  function onpanelkeydown(e: KeyboardEvent) {
    if (!panel || e.target instanceof HTMLInputElement) return;
    // ⌥↵ or ⇧F10 on a List opens the same menu a right-click does (Rename, Emoji…, Delete list…).
    if (isRowMenuKey(e) && e.target instanceof HTMLElement) {
      const id = e.target.dataset.dropNav?.startsWith('list:') ? e.target.dataset.dropNav.slice(5) : null;
      const entry = lists.find((l) => l.list.id === id);
      if (entry) {
        e.preventDefault();
        e.stopPropagation();
        const box = e.target.getBoundingClientRect();
        editing.openMenu(entry, box.left, box.bottom, e.target);
        return;
      }
    }
    // ⌥↑ / ⌥↓ on a List moves it one place (the Manual sort only, as with dragging).
    const dir = reorderKey(e);
    const listId = e.target instanceof HTMLElement ? e.target.dataset.listRow : undefined;
    if (dir !== null && e.target instanceof HTMLElement && e.target.dataset.dropNav?.startsWith('list:')) {
      e.preventDefault();
      e.stopPropagation();
      if (listId === undefined) notify('Sort Lists by Manual to move them');
      else void moveList(e.target.dataset.dropNav.slice(5), dir);
      return;
    }
    const buttons = [...panel.querySelectorAll<HTMLElement>('button:not([disabled])')];
    const next = rovingIndex(buttons.length, buttons.indexOf(e.target as HTMLElement), e.key);
    if (next === null) return;
    e.preventDefault();
    e.stopPropagation();
    buttons[next]?.focus();
  }

  const row =
    'flex h-8 w-full cursor-pointer items-center gap-2.5 rounded-sm px-2.5 text-left text-sm text-ink transition-colors duration-(--dur) ease-out hover:bg-hover';
</script>

<button
  bind:this={anchor}
  type="button"
  aria-haspopup="dialog"
  aria-expanded={open}
  aria-label={shown.active ? `Lists, ${shown.label} is open` : 'Lists'}
  data-drag-hover="lists"
  onclick={() => (open = !open)}
  class="inline-flex h-[max(1.75rem,calc(var(--row)-8px))] min-w-0 max-w-56 cursor-pointer items-center gap-1.5 rounded-sm px-2.5 text-sm font-medium transition-colors duration-(--dur) ease-out
    {shown.active
    ? 'bg-[color-mix(in_srgb,var(--hue-todo)_16%,var(--surface-2))] font-semibold text-ink'
    : 'bg-surface-2 text-muted hover:text-ink'}"
>
  {#if shown.active}<ListGlyph emoji={shown.emoji} />{/if}
  <span class="truncate">{shown.label}</span>
  <ChevronDown class="size-3.5 shrink-0 transition-transform duration-(--dur) ease-out {open ? 'rotate-180' : ''}" />
</button>

<!-- Opened by a drag the menu leaves focus alone; otherwise it takes it, so Tab walks its rows. -->
<Popover bind:open {anchor} label="Lists" flush capHeight autofocus={!openedByDrag} edge={16}>
  <div bind:this={panel} role="presentation" onkeydown={onpanelkeydown} class="flex min-h-0 w-64 flex-col">
    <div class="flex items-center justify-between pr-0.5 pl-2.5">
      <span class="text-xs font-medium text-faint">Lists</span>
      <ListSortButton {sortedBy} canDrag size="sm" beside="[data-popover-content]" tooltip={false} />
    </div>
    <div class="flex min-h-0 flex-col gap-0.5 overflow-y-auto">
      <div data-list-tree class="flex flex-col gap-0.5">
        {#each lists as entry (entry.list.id)}
          {#if editing.renaming === entry.list.id}
            <div class="flex min-h-8 items-center gap-2.5 rounded-sm bg-surface px-2.5">
              <ListGlyph emoji={entry.list.emoji} />
              <ListNameField
                class="flex-1"
                label="List name"
                value={entry.list.name}
                onsubmit={(name) => editing.rename(entry.list.id, name)}
                oncancel={() => (editing.renaming = null)}
              />
            </div>
          {:else}
            {@const here = todoNav.view.kind === 'list' && sameView(todoNav.view, listView(entry.list.id))}
            <button
              bind:this={rows[entry.list.id]}
              type="button"
              aria-current={here ? 'page' : undefined}
              data-drop-nav="list:{entry.list.id}"
              data-list-row={sortedBy === 'manual' ? entry.list.id : undefined}
              onclick={() => {
                // The lift after a long-press must not also open the List.
                if (pressOf(entry).fired) pressOf(entry).fired = false;
                else go(entry.list.id);
              }}
              oncontextmenu={(e) => {
                e.preventDefault();
                editing.openMenu(entry, e.clientX, e.clientY, rows[entry.list.id]);
              }}
              onpointerdown={(e) => {
                if (touchLike(e)) pressOf(entry).start(e.clientX, e.clientY);
                else if (sortedBy === 'manual') drag.pressList(e, entry.list);
              }}
              onpointermove={(e) => touchLike(e) && pressOf(entry).move(e.clientX, e.clientY)}
              onpointerup={() => pressOf(entry).cancel()}
              onpointercancel={() => pressOf(entry).cancel()}
              class="{row} {here ? 'bg-active font-semibold' : ''}
                {drag.nav === `list:${entry.list.id}` ? 'bg-hover shadow-[inset_0_0_0_1.5px_var(--hue-todo)]' : ''}
                {drag.item?.kind === 'list' && drag.draggedId === entry.list.id ? 'opacity-40' : ''}"
            >
              <ListGlyph emoji={entry.list.emoji} />
              <span class="min-w-0 flex-1 truncate">{entry.list.name}</span>
              {#if entry.open_count > 0}
                <span class="text-xs font-normal text-muted tabular-nums">{entry.open_count}</span>
              {/if}
            </button>
          {/if}
        {:else}
          <p class="px-2.5 py-1.5 text-sm text-faint">No Lists yet</p>
        {/each}
      </div>
      {#if creating}
        <div class="flex min-h-8 items-start gap-2.5 rounded-sm bg-surface px-2.5 py-1.5">
          <ListGlyph emoji={null} class="mt-px" />
          <ListNameField
            class="flex-1"
            label="New list name"
            placeholder="List name"
            onsubmit={create}
            oncancel={() => {
              creating = false;
              void tick().then(() => plus?.focus());
            }}
          />
        </div>
      {:else}
        <button bind:this={plus} type="button" onclick={() => (creating = true)} class="{row} text-hue-todo">
          <ListPlus class="size-4 shrink-0" />
          <span class="flex-1 font-medium">New list</span>
        </button>
      {/if}
    </div>
  </div>
</Popover>

<ListEditingHost {editing} {lists} emojiAnchor={editing.emojiFor ? (rows[editing.emojiFor.list.id] ?? anchor) : null} emojiSide="right" menuBeside />
<DragLayer kind="list" />
