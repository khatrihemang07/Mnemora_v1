<!-- ChangesCard: what a Run changed, above the answer's footer. "Changed 3 things · Undo all", then a
     row per change (an icon, the line, and Undo on hover or focus; always shown on a phone). Clicking
     a row opens the item. An undone row is struck through with "Undone · Redo". It also shows while
     the Run is still streaming, from the Tool results so far. -->
<script lang="ts">
  import BookOpen from '~icons/lucide/book-open';
  import SquareCheck from '~icons/lucide/square-check';
  import Undo2 from '~icons/lucide/undo-2';
  import { undoChange } from '../../lib/activity/undo-actions.svelte';
  import { recordKey } from '../../lib/activity/undo';
  import type { ChangeMade, RecordRef } from '../../lib/ipc/bindings';
  import { routeForLink } from '../../shell/deep-links';
  import { moduleContext } from '../../shell/module-context';
  import { modules } from '../../shell/registry';
  import { notify } from '../../lib/ui/toast';
  import Button from '../../lib/ui/Button.svelte';
  import { changeLine, changesHeading, hasRecord, undoAllOrder } from './changes';

  interface Props {
    changes: readonly ChangeMade[];
  }
  let { changes }: Props = $props();

  /** Changes undone from here this session, by record: the Undo's own record is what Redo undoes. */
  let undone = $state<Record<string, RecordRef>>({});
  let busy = $state(false);
  const undoneKeys = $derived(new Set(Object.keys(undone)));
  const remaining = $derived(undoAllOrder(changes, undoneKeys));

  function open(change: ChangeMade) {
    const link =
      change.module === 'todo'
        ? `mnemora://todo?view=all&task=${encodeURIComponent(change.id)}`
        : `mnemora://journal?entry=${encodeURIComponent(change.id)}`;
    moduleContext.navigate(routeForLink(link, modules));
  }

  async function undo(change: ChangeMade, quiet = false) {
    if (!hasRecord(change) || busy) return;
    busy = true;
    const key = recordKey(change.record);
    const result = await undoChange(change.record, changeLine(change), {
      quiet,
      onresult: (r) => (undone = { ...undone, [key]: r.new_record }),
    });
    busy = false;
    return result;
  }

  async function redo(change: ChangeMade) {
    if (!hasRecord(change) || busy) return;
    const key = recordKey(change.record);
    const undoRecord = undone[key];
    if (!undoRecord) return;
    busy = true;
    const result = await undoChange(undoRecord, changeLine(change), { quiet: true });
    busy = false;
    if (result) {
      const { [key]: _gone, ...rest } = undone;
      undone = rest;
    }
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
        <Button variant="ghost" size="sm" disabled={busy} onclick={() => void undoAll()}>Undo all</Button>
      {/if}
    </header>
    <ul class="flex flex-col">
      {#each changes as change, index (change.record ? recordKey(change.record) : `${change.id}-${index}`)}
        {@const Icon = change.module === 'todo' ? SquareCheck : BookOpen}
        {@const isUndone = change.record ? recordKey(change.record) in undone : false}
        <li
          class="group flex items-center gap-2 border-b border-line px-3 py-1.5 last:border-b-0 phone:min-h-11"
          style="--h: var({change.module === 'todo' ? '--hue-todo' : '--hue-journal'})"
        >
          <Icon class="size-3.5 shrink-0 text-(--h)" />
          <button
            type="button"
            class="min-w-0 flex-1 cursor-pointer truncate rounded-xs text-left font-content text-sm hover:underline {isUndone
              ? 'text-faint line-through decoration-faint'
              : 'text-ink'}"
            onclick={() => open(change)}
          >
            {changeLine(change)}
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
              aria-label="Undo {changeLine(change)}"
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
