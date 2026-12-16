<!-- NextGroups: Next items under their kind's plain-language label, in the order Next gives them. -->
<script lang="ts">
  import type { NextItem } from '../../lib/ipc/bindings';
  import NextRow from './NextRow.svelte';
  import type { NextGroup } from './next-items';

  interface Props {
    groups: NextGroup[];
    /** Opens what an item is about; items about nothing get no button. */
    onopen: (item: NextItem) => void;
    /** Dismisses an item; leave out where Next cannot be dismissed. */
    ondismiss?: (item: NextItem) => void;
  }

  let { groups, onopen, ondismiss }: Props = $props();
</script>

<div class="flex flex-col gap-3">
  {#each groups as group (group.kind)}
    <section aria-label={group.label}>
      <h3 class="mb-0.5 text-2xs font-semibold tracking-[0.08em] text-faint uppercase">{group.label}</h3>
      <div class="flex flex-col">
        {#each group.items as item (item.key ?? item.line)}
          <NextRow
            {item}
            onopen={item.source_id ? () => onopen(item) : undefined}
            ondismiss={ondismiss ? () => ondismiss(item) : undefined}
          />
        {/each}
      </div>
    </section>
  {/each}
</div>
