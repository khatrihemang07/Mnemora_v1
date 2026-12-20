<!--
  ListSortButton: the ⋯ on a "Lists" heading. It opens the "Sort Lists by" choice menu (Manual, Name
  A–Z or Z–A, Most open, Oldest first), kept as a Preference, and turns into the sort icon in the
  Todo hue while a sort other than Manual is on. `canDrag` says Manual is a drag order here (the
  phone's sheet has no drag).
-->
<script lang="ts">
  import ArrowDownWideNarrow from '~icons/lucide/arrow-down-wide-narrow';
  import Ellipsis from '~icons/lucide/ellipsis';
  import type { ListSort } from '../../lib/ipc/bindings';
  import IconButton from '../../lib/ui/IconButton.svelte';
  import Menu from '../../lib/ui/Menu.svelte';
  import { listSortItems } from './list-actions';

  interface Props {
    sortedBy: ListSort;
    canDrag: boolean;
    size?: 'sm' | 'md';
    /**
     * A CSS selector for the panel the button sits in: the menu then opens beside that whole panel
     * (to its right, or its left when there is no room), never over its rows.
     */
    beside?: string;
    /** No hover tooltip (inside a panel). */
    tooltip?: boolean;
  }
  let { sortedBy, canDrag, size = 'md', beside, tooltip = true }: Props = $props();

  let open = $state(false);
  let button = $state<HTMLButtonElement | null>(null);
  let target = $state<HTMLElement | null>(null);
  const items = $derived(listSortItems(sortedBy, canDrag));
</script>

<IconButton
  bind:ref={button}
  icon={sortedBy === 'manual' ? Ellipsis : ArrowDownWideNarrow}
  label="Sort Lists"
  {size}
  {tooltip}
  onclick={() => {
    target = beside ? (button?.closest<HTMLElement>(beside) ?? null) : null;
    open = true;
  }}
  class={sortedBy === 'manual' ? '' : 'text-hue-todo!'}
/>
<Menu
  bind:open
  anchor={button}
  beside={target}
  {items}
  label="Sort Lists"
  heading="Sort Lists by"
  restoreOnPick
  side={beside ? 'right' : 'bottom'}
  edge={16}
/>
