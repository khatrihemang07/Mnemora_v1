<!--
  ItemHistory: one item's History as a rail of its rows, newest first: a glyph in the Module's hue,
  what changed (kind in bold, the rest muted, a passage of text in quotes) and, small, when and on
  which device. It is the same Activity filtered to the item. Task and Entry Histories (and the
  Activity page's side panel) all draw it. `onresolve` is a Conflict row's Resolve link.
-->
<script lang="ts">
  import { createQuery } from '@tanstack/svelte-query';
  import type { ActivityItem, ActivityRowView } from '../ipc/bindings';
  import { clock } from '../time/clock.svelte';
  import type { TimeFormat } from '../time/format';
  import ErrorBanner from '../ui/ErrorBanner.svelte';
  import Skeleton from '../ui/Skeleton.svelte';
  import { kindIcon } from './kind-icons';
  import { itemHistoryQuery, optionsQuery } from './queries';
  import { changeParts, hueOf, isConflict, originText, stampText } from './rows';

  interface Props {
    item: ActivityItem;
    timeFormat: TimeFormat;
    onresolve?: (row: ActivityRowView) => void;
  }
  let { item, timeFormat, onresolve }: Props = $props();

  const history = createQuery(() => itemHistoryQuery(item));
  const options = createQuery(() => optionsQuery);
  const rows = $derived(history.data?.days.flatMap((d) => d.rows) ?? []);

  // Ticks the "today" of the small print along.
  $effect(() => clock.subscribe());
</script>

<div data-item-history>
  {#if history.isError}
    <ErrorBanner error={history.error} onretry={() => history.refetch()} />
  {:else if history.isPending}
    <Skeleton class="h-24 w-full" />
  {:else}
    <ol class="flex flex-col">
      {#each rows as r (r.key)}
        {@const Icon = kindIcon(r.kind)}
        {@const change = changeParts(options.data?.kinds, r)}
        {@const origin = originText(r)}
        <li
          class="flex items-start gap-3 py-2"
          style="--h: var({hueOf(r.item.module)})"
          data-history-row={r.key}
        >
          <span
            class="mt-px grid size-6 shrink-0 place-items-center rounded-full bg-[color-mix(in_oklch,var(--h)_16%,transparent)] text-(--h)"
          >
            <Icon class="size-3.5" />
          </span>
          <div class="min-w-0 flex-1 text-sm">
            <div class="wrap-anywhere">
              <span class="font-semibold text-ink">{change.label}</span>{#if change.rest}<span class="text-faint"> · </span><span class="text-muted">{change.rest}</span>{/if}
              {#if isConflict(r)}
                <button
                  type="button"
                  class="ml-1 cursor-pointer rounded-sm font-semibold text-warning-ink hover:underline"
                  onclick={() => onresolve?.(r)}
                >
                  Resolve
                </button>
              {/if}
            </div>
            {#if r.excerpt}<div class="text-muted italic wrap-anywhere">‘{r.excerpt}’</div>{/if}
            <div class="text-xs text-faint">
              {stampText(r.at, clock.now, timeFormat)}{#if origin} · {origin}{/if}
            </div>
          </div>
        </li>
      {/each}
    </ol>
  {/if}
</div>
