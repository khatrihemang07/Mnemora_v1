<!--
  ItemHistoryPanel: an item's History beside the page on a desktop, in a bottom Sheet on a phone,
  with the item's title (struck through when deleted), how many changes it has and an Open button
  that takes the person to the item. The parent shows it while an item is picked and calls `onclose`;
  Escape closes the desktop panel (the phone's Sheet closes itself).
-->
<script lang="ts">
  import { createQuery } from '@tanstack/svelte-query';
  import ArrowUpRight from '~icons/lucide/arrow-up-right';
  import X from '~icons/lucide/x';
  import { bareKeyFires, overlayOpenIn } from '../bare-key';
  import type { ActivityItem, ActivityRowView } from '../ipc/bindings';
  import type { TimeFormat } from '../time/format';
  import Button from '../ui/Button.svelte';
  import IconButton from '../ui/IconButton.svelte';
  import Sheet from '../ui/Sheet.svelte';
  import { viewport } from '../viewport.svelte';
  import ItemHistory from './ItemHistory.svelte';
  import { moduleIcon } from './kind-icons';
  import { itemHistoryQuery } from './queries';
  import { panelAsSheet } from './panel-mode';
  import { historySubtitle, hueOf } from './rows';

  interface Props {
    item: ActivityItem;
    timeFormat: TimeFormat;
    onclose: () => void;
    /** Open button: the item's place. Not offered for a deleted item. */
    onopen: (row: ActivityRowView) => void;
    onresolve?: (row: ActivityRowView) => void;
  }
  let { item, timeFormat, onclose, onopen, onresolve }: Props = $props();

  const history = createQuery(() => itemHistoryQuery(item));
  const rows = $derived(history.data?.days.flatMap((d) => d.rows) ?? []);
  const latest = $derived(rows[0]);
  const deleted = $derived(latest?.status === 'deleted');
  const Icon = $derived(moduleIcon(item.module));
  const count = $derived(rows.length);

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

  // Escape closes the side panel, as it closes the phone's Sheet: unless something is being typed,
  // a dialog or menu is open, or another handler (a drag, a popover) already took the key (ADR 0011).
  function onkeydown(e: KeyboardEvent) {
    if (asSheet) return;
    if (bareKeyFires(e, 'Escape', { target: e.target, overlayOpen: overlayOpenIn(document) })) {
      e.preventDefault();
      onclose();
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
        {historySubtitle(item.module, count)}
      </p>
    </div>
    {#if !asSheet}
      <IconButton icon={X} label="Close History" size="sm" variant="quiet" onclick={onclose} />
    {/if}
  </header>
  {#if latest && !deleted}
    <Button variant="primary" size="sm" class="mb-3 self-start" onclick={() => {
        onopen(latest);
        if (asSheet) onclose();
      }}>
      <ArrowUpRight class="size-3.5" />
      Open
    </Button>
  {/if}
  <ItemHistory {item} {timeFormat} {onresolve} />
{/snippet}
