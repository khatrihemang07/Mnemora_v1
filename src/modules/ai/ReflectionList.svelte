<!--
  ReflectionList: every Reflection that has been made, grouped Days, Weeks and Months, newest first,
  seven at a time per group. A row names its period and shows the verdict; it opens the Reflection.
-->
<script lang="ts">
  import { createInfiniteQuery, createQuery } from '@tanstack/svelte-query';
  import Sparkles from '~icons/lucide/sparkles';
  import type { Reflection, ReflectionKind } from '../../lib/ipc/bindings';
  import Button from '../../lib/ui/Button.svelte';
  import EmptyState from '../../lib/ui/EmptyState.svelte';
  import ErrorBanner from '../../lib/ui/ErrorBanner.svelte';
  import GroupLabel from '../../lib/ui/GroupLabel.svelte';
  import ListRow from '../../lib/ui/ListRow.svelte';
  import LoaderCircle from '~icons/lucide/loader-circle';
  import TextLink from '../../lib/ui/TextLink.svelte';
  import { tryReflectionsNow } from './next-actions';
  import { reflectionsBar, emptyDescription } from './reflection-text';
  import { useLocalContext } from './reflections-local.svelte';
  import { listsSettled } from './reflection-lists';
  import { reflectionListOptions, reflectionStatusOptions } from './queries';
  import { KIND_GROUP_LABEL, KIND_ORDER, periodLabel } from './reflection-period';

  interface Props {
    onopen: (kind: ReflectionKind, start: string) => void;
    /** Opens AI Settings, where Reflections are switched on. */
    onsettings: () => void;
  }

  let { onopen, onsettings }: Props = $props();

  const day = createInfiniteQuery(() => reflectionListOptions('day'));
  const week = createInfiniteQuery(() => reflectionListOptions('week'));
  const month = createInfiniteQuery(() => reflectionListOptions('month'));
  const status = createQuery(() => reflectionStatusOptions);
  const local = useLocalContext();
  const bar = $derived(reflectionsBar(status.data ?? null));

  const lists = { day, week, month };
  const itemsOf = (kind: ReflectionKind): Reflection[] =>
    lists[kind].data?.pages.flatMap((page) => page.items) ?? [];
  const settled = $derived(listsSettled(KIND_ORDER.map((kind) => lists[kind])));
  const empty = $derived(settled && KIND_ORDER.every((kind) => itemsOf(kind).length === 0));
  const failed = $derived(KIND_ORDER.map((kind) => lists[kind]).find((list) => list.isError));
</script>

<div class="mx-auto flex w-full max-w-(--page-width) flex-col">
  {#if bar}
    <p class="mb-3 flex items-center gap-2 text-sm text-muted" role="status">
      {#if bar.kind === 'making'}
        <LoaderCircle class="size-4 shrink-0 motion-safe:animate-spin" aria-hidden="true" />
      {/if}
      <span>
        {bar.text}
        {#if bar.kind !== 'making'}
          ·
          <TextLink
            class="font-semibold underline underline-offset-2"
            onclick={() => void tryReflectionsNow(local.context())}>Try now</TextLink
          >
        {/if}
      </span>
    </p>
  {/if}
  {#if failed}
    <ErrorBanner
      error={failed.error}
      onretry={() => KIND_ORDER.forEach((kind) => void lists[kind].refetch())}
    />
  {:else if !settled}
    <p class="text-sm text-muted" aria-busy="true">Loading…</p>
  {:else if empty}
    <EmptyState
      icon={Sparkles}
      hue="--hue-ai"
      title="No Reflections yet"
      description={emptyDescription(status.data ?? null)}
    >
      {#snippet action()}
        {#if status.data?.enabled !== true}
          <Button variant="primary" onclick={onsettings}>Open AI Settings</Button>
        {/if}
      {/snippet}
    </EmptyState>
  {:else}
    {@const firstKind = KIND_ORDER.find((kind) => itemsOf(kind).length > 0)}
    {#each KIND_ORDER as kind (kind)}
      {@const items = itemsOf(kind)}
      {#if items.length > 0}
        <section aria-label={KIND_GROUP_LABEL[kind]}>
          <GroupLabel class={kind === firstKind ? 'pt-0!' : ''}>{KIND_GROUP_LABEL[kind]}</GroupLabel>
          <div class="mt-1 flex flex-col">
            {#each items as reflection (reflection.id)}
              <ListRow
                as="button"
                type="button"
                class="flex cursor-pointer flex-col items-start gap-0.5 px-2.5 py-2.5 text-left"
                onclick={() => onopen(reflection.kind, reflection.start_date)}
              >
                <span class="text-sm font-semibold text-ink">{periodLabel(reflection.kind, reflection.start_date)}</span>
                <span data-user-text class="line-clamp-2 font-content text-muted">{reflection.verdict}</span>
              </ListRow>
            {/each}
          </div>
          {#if lists[kind].hasNextPage}
            <div class="mt-1">
              <Button
                variant="ghost"
                size="sm"
                disabled={lists[kind].isFetchingNextPage}
                onclick={() => void lists[kind].fetchNextPage()}
              >
                Show more {KIND_GROUP_LABEL[kind].toLowerCase()}
              </Button>
            </div>
          {/if}
        </section>
      {/if}
    {/each}
  {/if}
</div>
