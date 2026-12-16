<!--
  HomeCard: "Next" on Home, right after the greeting. Yesterday's Next as up to five items grouped by
  kind; each opens its Entry or Task, × (desktop) or a swipe (phone) dismisses it with Undo, and
  "Read yesterday's Reflection" opens the Reflection. Everything else is quiet small print under it:
  "Reflecting on yesterday…" while the Day is made (the previous Next stays), or "Waiting for ‹Provider›
  · Try now". With Reflections off the card is hidden (a card inviting you to switch them on would
  nag; AI Settings holds the switch). Refreshes on the Reflections event (see ReflectionsHost).
-->
<script lang="ts">
  import { createQuery } from '@tanstack/svelte-query';
  import Sparkles from '~icons/lucide/sparkles';
  import { commands, type NextItem } from '../../lib/ipc/bindings';
  import { queryClient } from '../../lib/ipc/query-client';
  import { unwrap } from '../../lib/ipc/unwrap';
  import type { HomeCardProps } from '../../lib/router';
  import Button from '../../lib/ui/Button.svelte';
  import Card from '../../lib/ui/Card.svelte';
  import { notifyError } from '../../lib/ui/toast';
  import { reflectionPath } from './links';
  import { dismissNextItem, openNextItem } from './next-actions';
  import { groupNext, HOME_NEXT_LIMIT } from './next-items';
  import TextLink from '../../lib/ui/TextLink.svelte';
  import NextGroups from './NextGroups.svelte';
  import { aiKeys, nextOptions, reflectionStatusOptions } from './queries';
    import { homeNote, olderDayName } from './reflection-text';
  import { useLocalContext } from './reflections-local.svelte';

  let { ctx }: HomeCardProps = $props();

  const local = useLocalContext();
  const next = createQuery(() => nextOptions(local.today));
  const status = createQuery(() => reflectionStatusOptions);

  const note = $derived(homeNote(status.data ?? null, next.data ?? null, local.today));
  const groups = $derived(groupNext(next.data?.items ?? [], HOME_NEXT_LIMIT));
  /** Shown once Reflections are known to be on, and there is a Next to show or something to say. */
  const shown = $derived(status.data?.enabled === true && (next.data != null || note !== null));
  const older = $derived(next.data ? olderDayName(next.data.date, local.today) : '');
  const readLabel = $derived(
    next.data?.current
      ? 'Read yesterday’s Reflection'
      : next.data
        ? `Read ${older}`
        : '',
  );

  function open(item: NextItem) {
    if (next.data) void openNextItem(item, { kind: 'day', start: next.data.date });
  }

  function readReflection() {
    if (next.data) ctx.navigate(reflectionPath(next.data.reflection_id));
  }

  async function tryNow() {
    try {
      const result = await unwrap(commands.aiReflectionsTryNow(local.context()));
      queryClient.setQueryData(aiKeys.reflectionStatus, result);
      void queryClient.invalidateQueries({ queryKey: aiKeys.reflections });
    } catch (failure) {
      notifyError(failure instanceof Error ? failure.message : 'Could not try now.');
    }
  }
</script>

{#if shown}
  <section aria-label="Next" data-home-next>
    <Card>
      <div class="flex items-center gap-2.5">
        <span
          class="grid size-8 shrink-0 place-items-center rounded-full bg-[color-mix(in_oklch,var(--hue-ai)_14%,transparent)] text-(--hue-ai)"
        >
          <Sparkles class="size-4" />
        </span>
        <h2 class="font-content font-(weight:--display-weight) text-ink">Next</h2>
      </div>
      {#if next.data && groups.length > 0}
        <div class="mt-3">
          <NextGroups
            {groups}
            onopen={open}
            ondismiss={(item) => void dismissNextItem(item, local.today)}
          />
        </div>
      {:else if next.data}
        <p class="mt-3 font-content text-sm text-muted">Nothing open from yesterday.</p>
      {/if}
      {#if next.data && !next.data.current}
        <p class="mt-3 text-xs text-muted">From {older}</p>
      {/if}
      {#if next.data}
        <div class="mt-2 -mb-1 -ml-2.5">
          <Button size="sm" variant="ghost" onclick={readReflection}>{readLabel}</Button>
        </div>
      {/if}
      {#if note}
        <p class="{next.data ? '' : 'mt-3'} text-xs text-muted" role="status">
          {note.text}
          {#if note.kind === 'waiting'}
            ·
            <TextLink class="font-semibold underline underline-offset-2" onclick={() => void tryNow()}
              >Try now</TextLink
            >
          {/if}
        </p>
      {/if}
    </Card>
  </section>
{/if}
