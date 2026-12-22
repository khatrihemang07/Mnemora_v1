<!-- ChangesCard: what a Run changed, above the answer's footer. "Changed 3 things · Undo all", then a
     row per change (an icon, the line, and Undo on hover or focus; always shown on a phone). Clicking
     a row opens the item. An undone row is struck through with "Undone · Redo". It also shows while
     the Run is still streaming, from the Tool results so far. -->
<script lang="ts">
  import BookOpen from '~icons/lucide/book-open';
  import SquareCheck from '~icons/lucide/square-check';
  import { createQuery } from '@tanstack/svelte-query';
  import Undo2 from '~icons/lucide/undo-2';
  import { undoChange } from '../../lib/activity/undo-actions.svelte';
  import { recordKey } from '../../lib/activity/undo';
  import { undoneByKey, undoneQuery } from '../../lib/activity/queries';
  import { readCore } from '../../lib/settings/core';
  import { settingsQuery } from '../../lib/settings/queries';
  import { hueOf } from '../../lib/activity/rows';
  import type { ChangeMade } from '../../lib/ipc/bindings';
  import { routeForLink } from '../../shell/deep-links';
  import { moduleContext } from '../../shell/module-context';
  import { modules } from '../../shell/registry';
  import { notify } from '../../lib/ui/toast';
  import Button from '../../lib/ui/Button.svelte';
  import { changeLine, changesHeading, changeLink, hasRecord, undoAllOrder } from './changes';

  interface Props {
    changes: readonly ChangeMade[];
  }
  let { changes }: Props = $props();

  /**
   * Which changes were undone, by record, and by which Undo (what Redo undoes): read from the change
   * log, so it holds after a reload and when another device undid it. Every Undo refreshes it.
   */
  const settings = createQuery(() => settingsQuery);
  const timeFormat = $derived(readCore(settings.data?.values).timeFormat);
  const found = createQuery(() => undoneQuery(changes.filter(hasRecord).map((c) => c.record)));
  const undone = $derived(undoneByKey(found.data));
  const undoneKeys = $derived(new Set(undone.keys()));
  let busy = $state(false);
  const remaining = $derived(undoAllOrder(changes, undoneKeys));

  function open(change: ChangeMade) {
    moduleContext.navigate(routeForLink(changeLink(change), modules));
  }

  async function undo(change: ChangeMade, quiet = false) {
    if (!hasRecord(change) || busy) return;
    busy = true;
    const result = await undoChange(change.record, change.title.trim() || changeLine(change, timeFormat), { quiet });
    busy = false;
    return result;
  }

  async function redo(change: ChangeMade) {
    if (!hasRecord(change) || busy) return;
    const undoRecord = undone.get(recordKey(change.record));
    if (!undoRecord) return;
    busy = true;
    await undoChange(undoRecord, change.title.trim() || changeLine(change, timeFormat), { quiet: true });
    busy = false;
  }

  async function undoAll() {
    if (busy) return;
    let done = 0;
    for (const change of remaining) {
      const result = await undo(change, true);
      if (!result) break;
      done += 1;
    }
    if (done > 0) notify(`Undid ${done} ${done === 1 ? 'change' : 'changes'}`);
  }
</script>

{#if changes.length > 0}
  <section
    class="flex flex-col rounded-md border border-line bg-surface"
    aria-label="Changes made"
    data-changes-card
  >
    <header class="flex items-center gap-2 border-b border-line px-3 py-2">
      <h3 class="min-w-0 flex-1 text-sm font-semibold text-ink">{changesHeading(changes.length)}</h3>
      {#if remaining.length > 0}
        <Button variant="ghost" size="sm" class="phone:h-11 phone:px-3" disabled={busy} onclick={() => void undoAll()}>Undo all</Button>
      {/if}
    </header>
    <ul class="flex flex-col">
      {#each changes as change, index (change.record ? recordKey(change.record) : `${change.id}-${index}`)}
        {@const Icon = change.module === 'todo' ? SquareCheck : BookOpen}
        {@const isUndone = change.record ? undone.has(recordKey(change.record)) : false}
        <li
          class="group flex items-center gap-2 border-b border-line px-3 py-1.5 last:border-b-0 phone:min-h-11"
          style="--h: var({hueOf(change.module)})"
        >
          <Icon class="size-3.5 shrink-0 text-(--h)" />
          <button
            type="button"
            class="min-w-0 flex-1 cursor-pointer line-clamp-2 rounded-xs text-left font-content text-sm hover:underline {isUndone
              ? 'text-faint line-through decoration-faint'
              : 'text-ink'}"
            onclick={() => open(change)}
          >
            {changeLine(change, timeFormat)}
          </button>
          {#if isUndone}
            <span class="shrink-0 text-xs text-muted">Undone</span>
            <button
              type="button"
              class="inline-flex shrink-0 cursor-pointer items-center rounded-sm px-1.5 text-xs font-semibold text-accent hover:underline phone:min-h-11"
              disabled={busy}
              onclick={() => void redo(change)}
            >
              Redo
            </button>
          {:else if hasRecord(change)}
            <button
              type="button"
              aria-label="Undo {changeLine(change, timeFormat)}"
              class="inline-flex shrink-0 cursor-pointer items-center gap-1 rounded-sm px-1.5 py-0.5 text-xs font-semibold text-muted transition-opacity duration-(--dur) ease-out hover:text-ink focus-visible:opacity-100 group-focus-within:opacity-100 phone:min-h-11 phone:opacity-100 desktop:opacity-0 desktop:group-hover:opacity-100"
              disabled={busy}
              onclick={() => void undo(change)}
            >
              <Undo2 class="size-3.5" />
              Undo
            </button>
          {/if}
        </li>
      {/each}
    </ul>
  </section>
{/if}
