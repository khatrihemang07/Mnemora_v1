<!--
  ReflectionBacklog: the Backlog's status line under the pager ("Making 4 of 36 · Nov 2026 · Pause ·
  View") and the list View opens: a Popover on a desktop, a Sheet on a phone, with the queued periods
  in order and their state, a remove button on each, Clear, and Pause or Resume (pinned under the
  list: the Sheet's footer on a phone). The line has no height while nothing is queued, and opens
  smoothly. The Reflections event keeps the status and the list current.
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

{#snippet actions()}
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
{/snippet}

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
  </div>
{/snippet}

<!-- The line lives outside the scrolling document and opens and closes smoothly, so the text under it does not jump. -->
<div
  class="grid shrink-0 px-(--pad) transition-[grid-template-rows] duration-(--dur) ease-out motion-reduce:transition-none {line
    ? 'grid-rows-[1fr]'
    : 'grid-rows-[0fr]'}"
>
  <div class="min-h-0 overflow-hidden">
    {#if line}
      <p
        bind:this={box}
        class="flex flex-wrap items-center justify-center gap-x-1.5 pb-2 text-sm text-muted"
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
  </div>
</div>

{#if viewport.isPhone}
  <!-- Clear and Pause are the sheet's footer: pinned, while the list scrolls above them. -->
  <Sheet {open} title="Backlog" onclose={() => (open = false)} footer={actions}>
    {@render rows()}
  </Sheet>
{:else}
  <Popover bind:open anchor={box} label="Backlog" align="center" capHeight>
    <div class="flex min-h-0 w-80 flex-col p-1">
      {@render rows()}
      {@render actions()}
    </div>
  </Popover>
{/if}
