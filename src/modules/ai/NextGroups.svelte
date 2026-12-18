<!-- NextGroups: Next items under their kind's plain-language label, in the order Next gives them. -->
<script lang="ts">
  import { tick } from 'svelte';
  import type { NextItem } from '../../lib/ipc/bindings';
  import type { NextContext } from './next-handled';
  import NextRow from './NextRow.svelte';
  import { focusAfterDismiss, type NextGroup } from './next-items';

  interface Props {
    groups: NextGroup[];
    /** Opens what an item is about; items about nothing get no button. */
    onopen: (item: NextItem) => void;
    /** Dismisses an item; leave out where Next cannot be dismissed. */
    ondismiss?: (item: NextItem) => void;
    /** The Reflection or So far the items are in; without it they cannot be acted on. */
    context?: NextContext | null;
  }

  let { groups, onopen, ondismiss, context = null }: Props = $props();

  let box = $state<HTMLElement | null>(null);
  /** A dismissed item's key and the keys to try for focus once it is gone (next row, then the one before). */
  let pending: { key: string; kind: string; near: string[] } | null = null;

  function dismiss(item: NextItem, group: NextGroup) {
    const key = item.key;
    pending = key
      ? { key, kind: group.kind, near: focusAfterDismiss(group.items.map((i) => i.key ?? ''), key) }
      : null;
    ondismiss?.(item);
  }

  // The parent removes the row some time after the tap: when the groups next lack it, focus moves
  // to its neighbour's first action, else the group's heading, so it never falls to the page.
  $effect(() => {
    const now = groups;
    const wait = pending;
    if (!wait || !box) return;
    if (now.some((g) => g.items.some((i) => i.key === wait.key))) return;
    pending = null;
    const host = box;
    void tick().then(() => {
      const active = document.activeElement;
      if (active && active !== document.body && host.contains(active)) return;
      for (const key of wait.near) {
        const row = host.querySelector(`[data-next-key="${CSS.escape(key)}"]`);
        const target = row?.querySelector<HTMLElement>('[data-action], [data-line]');
        if (target) return target.focus();
      }
      const heading =
        host.querySelector<HTMLElement>(`section[data-kind="${wait.kind}"] h3`) ??
        host.querySelector<HTMLElement>('h3');
      heading?.focus();
    });
  });
</script>

<div bind:this={box} class="flex flex-col gap-3">
  {#each groups as group (group.kind)}
    <section aria-label={group.label} data-kind={group.kind}>
      <h3 tabindex="-1" class="mb-0.5 outline-none text-2xs font-semibold tracking-[0.08em] text-faint uppercase">{group.label}</h3>
      <div class="flex flex-col">
        {#each group.items as item (item.key ?? item.line)}
          <NextRow
            {item}
            {context}
            onopen={item.source_id ? () => onopen(item) : undefined}
            ondismiss={ondismiss ? () => dismiss(item, group) : undefined}
          />
        {/each}
      </div>
    </section>
  {/each}
</div>
