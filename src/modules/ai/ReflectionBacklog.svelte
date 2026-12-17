<!--
  ReflectionBacklog: the Backlog's status line under the pager ("Making 4 of 36 · Nov 2026 · Pause ·
  View") and the list View opens: a Popover on a desktop, a Sheet on a phone, with the queued periods
  in order and their state, a remove button on each, Clear, and Pause or Resume. Nothing is drawn
  while nothing is queued. The Reflections event keeps the status and the list current.
-->
<script lang="ts">
  import { createQuery } from '@tanstack/svelte-query';
  import LoaderCircle from '~icons/lucide/loader-circle';
  import X from '~icons/lucide/x';
  import type { BacklogItem } from '../../lib/ipc/bindings';
  import { viewport } from '../../lib/viewport.svelte';
  import Button from '../../lib/ui/Button.svelte';
  import IconButton from '../../lib/ui/IconButton.svelte';
  import ListRow from '../../lib/ui/ListRow.svelte';
  import Popover from '../../lib/ui/Popover.svelte';
  import Sheet from '../../lib/ui/Sheet.svelte';
  import TextLink from '../../lib/ui/TextLink.svelte';
  import {
    clearBacklog,
    pauseBacklog,
    removeFromBacklog,
    resumeBacklog,
  } from './backlog-actions';
  import { backlogOptions, reflectionStatusOptions } from './queries';
  import { KIND_LABEL, periodLabel } from './reflection-period';
  import { backlogLine } from './reflection-text';

  const status = createQuery(() => reflectionStatusOptions);
  const line = $derived(status.data ? backlogLine(status.data.backlog) : null);

  let open = $state(false);
  let box = $state<HTMLElement | null>(null);
  const list = createQuery(() => ({ ...backlogOptions, enabled: open }));
  const items = $derived(list.data?.items ?? []);
  const paused = $derived(list.data?.paused ?? status.data?.backlog.paused ?? false);

  // The list closes with the Backlog: nothing left to show.
  $effect(() => {
    if (open && line === null && list.data && list.data.items.length === 0) open = false;
  });

  const rowName = (item: BacklogItem) =>
    `${KIND_LABEL[item.kind]} · ${periodLabel(item.kind, item.start_date)}`;

  function act() {
    if (line?.action === 'pause') void pauseBacklog();
    else void resumeBacklog();
  }
</script>

{#snippet rows()}
  <div class="flex min-h-0 flex-col gap-2">
    {#if items.length === 0}
      <p class="px-2 py-3 text-sm text-muted">Nothing is waiting.</p>
    {:else}
      <ul class="flex min-h-0 flex-col overflow-y-auto" aria-label="Queued Reflections">
        {#each items as item (`${item.kind}:${item.start_date}`)}
          <ListRow as="li" class="flex items-center gap-2 px-2.5 py-1.5">
            <span class="min-w-0 flex-1">
              <span class="block truncate text-sm text-ink">{rowName(item)}</span>
              <span
                class="flex items-center gap-1 text-xs {item.state === 'failed' ? 'text-danger' : 'text-muted'}"
              >
                {#if item.state === 'making'}
                  <LoaderCircle class="size-3 shrink-0 motion-safe:animate-spin" aria-hidden="true" />
                  Making now
                {:else if item.state === 'failed'}
                  {item.reason ?? 'Could not be made'}
                {:else}
                  Waiting
                {/if}
              </span>
            </span>
            <IconButton
              icon={X}
              variant="quiet"
              size="sm"
              tooltip={false}
              label="Remove {rowName(item)}"
              class="phone:size-11"
              onclick={() => void removeFromBacklog(item.kind, item.start_date)}
            />
          </ListRow>
        {/each}
      </ul>
    {/if}
    <div class="flex items-center justify-between gap-2 px-1 pt-1">
      <Button variant="ghost" size="sm" disabled={items.length === 0} onclick={() => void clearBacklog()}>
        Clear
      </Button>
      <Button
        variant="secondary"
        size="sm"
        onclick={() => void (paused ? resumeBacklog() : pauseBacklog())}
      >
        {paused ? 'Resume' : 'Pause'}
      </Button>
    </div>
  </div>
{/snippet}

{#if line}
  <p
    bind:this={box}
    class="flex flex-wrap items-center justify-center gap-x-1.5 text-sm text-muted"
    role="status"
  >
    {#if line.action === 'pause'}
      <LoaderCircle class="size-3.5 shrink-0 motion-safe:animate-spin" aria-hidden="true" />
    {/if}
    <span>{line.text}</span>
    <span aria-hidden="true">·</span>
    <TextLink class="font-semibold underline underline-offset-2" onclick={act}
      >{line.action === 'pause' ? 'Pause' : line.action === 'resume' ? 'Resume' : 'Try again'}</TextLink
    >
    <span aria-hidden="true">·</span>
    <TextLink class="font-semibold underline underline-offset-2" onclick={() => (open = true)}
      >View</TextLink
    >
  </p>
{/if}

{#if viewport.isPhone}
  <Sheet {open} title="Backlog" onclose={() => (open = false)}>
    {@render rows()}
  </Sheet>
{:else}
  <Popover bind:open anchor={box} label="Backlog" align="center" capHeight>
    <div class="flex min-h-0 w-80 flex-col p-1">{@render rows()}</div>
  </Popover>
{/if}
