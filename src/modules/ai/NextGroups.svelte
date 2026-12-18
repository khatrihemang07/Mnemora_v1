<!-- NextGroups: Next items under their kind's plain-language label, in the order Next gives them. -->
<script lang="ts" module>
  /**
   * The key of the item last dismissed from a list, kept outside the component: a Reflection page
   * unmounts its list when the last item goes, and an Undo remounts it.
   */
  let lastDismissed: string | null = null;
</script>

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
    /** Which items can be dismissed here (all, when left out). */
    canDismiss?: (item: NextItem) => boolean;
    /** The Reflection or So far the items are in; without it they cannot be acted on. */
    context?: NextContext | null;
  }

  let { groups, onopen, ondismiss, canDismiss, context = null }: Props = $props();

  let box = $state<HTMLElement | null>(null);
  /** A dismissed item's key and the neighbours' keys to try for focus once it is gone. */
  let pending: { key: string; near: string[] } | null = null;

  function dismiss(item: NextItem) {
    const key = item.key;
    // The neighbours are named now, from the list as it is, not from the one after the change.
    const all = groups.flatMap((g) => g.items.map((i) => i.key ?? ''));
    pending = key ? { key, near: focusAfterDismiss(all, key) } : null;
    lastDismissed = key ?? null;
    ondismiss?.(item);
  }

  // The parent removes the row some time after the tap: when the groups next lack it, focus moves
  // to the next row's first action (across groups), else the one before, so it never falls to the
  // page. Never scrolls: the person stays where they were.
  $effect(() => {
    const now = groups;
    const wait = pending;
    if (!box) return;
    // The item came back (the toast's Undo): its first action gets focus, if focus has fallen.
    const back = lastDismissed;
    if (back && !wait && now.some((g) => g.items.some((i) => i.key === back))) {
      lastDismissed = null;
      const host = box;
      void tick().then(() => {
        const active = document.activeElement;
        if (active && active !== document.body) return;
        const row = host.querySelector(`[data-next-key="${CSS.escape(back)}"]`);
        row?.querySelector<HTMLElement>('[data-action], [data-line]')?.focus({ preventScroll: true });
      });
      return;
    }
    if (!wait) return;
    if (now.some((g) => g.items.some((i) => i.key === wait.key))) return;
    pending = null;
    const host = box;
    void tick().then(() => {
      const active = document.activeElement;
      if (active && active !== document.body && host.contains(active)) return;
      for (const key of wait.near) {
        const row = host.querySelector(`[data-next-key="${CSS.escape(key)}"]`);
        const target = row?.querySelector<HTMLElement>('[data-action], [data-line]');
        if (target) return target.focus({ preventScroll: true });
      }
    });
  });
</script>

<div bind:this={box} class="flex flex-col gap-3">
  {#each groups as group (group.kind)}
    <section aria-label={group.label}>
      <h3 class="mb-0.5 text-2xs font-semibold tracking-[0.08em] text-faint uppercase">{group.label}</h3>
      <div class="flex flex-col">
        {#each group.items as item (item.key ?? item.line)}
          <NextRow
            {item}
            {context}
            onopen={item.source_id ? () => onopen(item) : undefined}
            ondismiss={ondismiss ? () => dismiss(item) : undefined}
            candismiss={canDismiss ? () => canDismiss(item) : undefined}
          />
        {/each}
      </div>
    </section>
  {/each}
</div>
