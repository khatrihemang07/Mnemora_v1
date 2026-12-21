<!--
  ItemHistoryPanel: an item's History beside the page on a desktop, in a bottom Sheet on a phone,
  with the item's title (struck through when deleted), how many changes it has and, under it, what
  can be done with the item: Open (or Restore, through the owning Module's manifest, when the item
  is deleted), "Show only this in the list" (the Activity page) or "See it in Activity →" (a Module's
  own page). The parent shows it while an item is picked and calls `onclose`; Escape closes the
  desktop panel (the phone's Sheet closes itself). The story pages in: "Show earlier" reads on.
-->
<script lang="ts">
  import { createInfiniteQuery, useQueryClient } from '@tanstack/svelte-query';
  import ArrowUpRight from '~icons/lucide/arrow-up-right';
  import ListFilter from '~icons/lucide/list-filter';
  import Undo2 from '~icons/lucide/undo-2';
  import X from '~icons/lucide/x';
  import { bareKeyFires, overlayOpenIn } from '../bare-key';
  import type { ItemRef, ActivityRowView } from '../ipc/bindings';
  import type { TimeFormat } from '../time/format';
  import Button from '../ui/Button.svelte';
  import { notifyError } from '../ui/toast';
  import IconButton from '../ui/IconButton.svelte';
  import Sheet from '../ui/Sheet.svelte';
  import { keyboardWasLastInput, trackPointerType } from '../ui/tooltip-gate';
  import { viewport } from '../viewport.svelte';
  import ItemHistory from './ItemHistory.svelte';
  import { moduleIcon } from './kind-icons';
  import { restorerOf } from './modules';
  import { historyRows, itemHistoryQuery } from './queries';
  import { panelAsSheet } from './panel-mode';
  import { historySubtitle, hueOf } from './rows';

  interface Props {
    item: ItemRef;
    timeFormat: TimeFormat;
    onclose: () => void;
    /** Open button: the item's place. A deleted item offers Restore instead. */
    onopen: (row: ActivityRowView) => void;
    onresolve?: (row: ActivityRowView) => void;
    /** "Show only this in the list": the Activity page narrows itself to the item. */
    onfilter?: (item: ItemRef, title: string) => void;
    /** "See it in Activity →": for a page that is not Activity. */
    onseeactivity?: (item: ItemRef, title: string) => void;
  }
  let { item, timeFormat, onclose, onopen, onresolve, onfilter, onseeactivity }: Props = $props();

  const client = useQueryClient();
  const history = createInfiniteQuery(() => itemHistoryQuery(item));
  const rows = $derived(historyRows(history.data?.pages));
  const latest = $derived(rows[0]);
  const deleted = $derived(latest?.status === 'deleted');
  const Icon = $derived(moduleIcon(item.module));
  const count = $derived(rows.length);
  const restore = $derived(restorerOf(item));
  let restoring = $state(false);

  async function restoreItem() {
    if (!restore || restoring) return;
    restoring = true;
    try {
      await restore();
      // The item is no longer deleted: its History (status, Open) and the list read again.
      await client.invalidateQueries({ queryKey: ['activity'] });
    } catch (e) {
      notifyError(e instanceof Error ? e.message : 'Could not restore it');
    } finally {
      restoring = false;
    }
  }

  // A Sheet on a phone, and also when the page beside the panel is too narrow for list plus panel.
  let anchor = $state<HTMLElement | null>(null);
  let hostWidth = $state(0);
  $effect(() => {
    const host = anchor?.parentElement;
    if (!host) return;
    const measure = () => (hostWidth = host.clientWidth);
    measure();
    const observer = new ResizeObserver(measure);
    observer.observe(host);
    return () => observer.disconnect();
  });
  const asSheet = $derived(panelAsSheet(hostWidth, viewport.isPhone));

  // Picked by a key (Enter on a row): focus moves into the panel, and Esc hands it back to the row.
  trackPointerType();
  let panel = $state<HTMLElement | null>(null);
  let opener: HTMLElement | null = null;
  $effect(() => {
    if (!panel || viewport.isPhone || !keyboardWasLastInput()) return;
    const from = document.activeElement;
    opener = from instanceof HTMLElement && from !== document.body ? from : null;
    (panel.querySelector<HTMLElement>('button, a[href]') ?? panel).focus({ preventScroll: true });
    return () => {
      opener = null;
    };
  });

  // Escape closes the side panel, as it closes the phone's Sheet: unless something is being typed,
  // a dialog or menu is open, or another handler (a drag, a popover) already took the key (ADR 0011).
  function onkeydown(e: KeyboardEvent) {
    if (asSheet) return;
    if (bareKeyFires(e, 'Escape', { target: e.target, overlayOpen: overlayOpenIn(document) })) {
      e.preventDefault();
      const back = opener;
      onclose();
      if (back?.isConnected && panel?.contains(document.activeElement)) back.focus({ preventScroll: true });
    }
  }
</script>

<svelte:window {onkeydown} />

<span class="hidden" bind:this={anchor} aria-hidden="true"></span>
{#if asSheet}
  <Sheet open title="History" {onclose} closable>
    {@render body()}
  </Sheet>
{:else}
  <aside
    class="flex h-full w-80 shrink-0 flex-col overflow-y-auto border-l border-line bg-surface px-4 py-3"
    aria-label="History"
    tabindex="-1"
    bind:this={panel}
    data-history-panel
  >
    {@render body()}
  </aside>
{/if}

{#snippet body()}
  <header class="mb-2 flex items-start gap-3" style="--h: var({hueOf(item.module)})">
    <span
      class="grid size-8 shrink-0 place-items-center rounded-sm bg-[color-mix(in_oklch,var(--h)_16%,transparent)] text-(--h)"
    >
      <Icon class="size-4" />
    </span>
    <div class="min-w-0 flex-1">
      <p class="truncate font-semibold text-ink {deleted ? 'line-through decoration-faint' : ''}">
        {latest?.title ?? '…'}
      </p>
      <p class="text-xs text-faint">
        {historySubtitle(item.module, count, history.hasNextPage)}
      </p>
    </div>
    {#if !asSheet}
      <IconButton icon={X} label="Close History" size="sm" variant="quiet" onclick={onclose} />
    {/if}
  </header>
  {#if latest}
    <div class="mb-3 flex flex-wrap items-center gap-2" data-history-actions>
      {#if !deleted}
        <Button variant="primary" size="sm" onclick={() => {
            onopen(latest);
            if (asSheet) onclose();
          }}>
          <ArrowUpRight class="size-3.5" />
          Open
        </Button>
      {:else if restore}
        <Button variant="primary" size="sm" disabled={restoring} onclick={() => void restoreItem()}>
          <Undo2 class="size-3.5" />
          Restore
        </Button>
      {/if}
      {#if onfilter}
        <Button variant="ghost" size="sm" onclick={() => {
            onfilter(item, latest.title);
            if (asSheet) onclose();
          }}>
          <ListFilter class="size-3.5" />
          Show only this in the list
        </Button>
      {/if}
      {#if onseeactivity}
        <Button variant="ghost" size="sm" onclick={() => onseeactivity(item, latest.title)}>
          See it in Activity →
        </Button>
      {/if}
    </div>
  {/if}
  <ItemHistory {item} {timeFormat} {onresolve} />
{/snippet}
