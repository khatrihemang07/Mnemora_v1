<!--
  ReflectionView: the document of one period on the Reflections page: the verdict in a sentence, the
  body in the serif answer style, Next, Sources as chips and small print (Updated ‹day›, Model ·
  Provider). Its states: a kept Reflection (flagged when its records changed since); a finished
  period with records and none ("Make a Reflection", with the cascade's progress); a finished quiet
  one; the current, unfinished one ("Reflect so far", kept in memory only, with its time and Refresh).
  The page puts the menu (Make again, Ask about this, Copy as Markdown) in its header: `items` hands
  it the rows.
-->
<script lang="ts">
  import { createQuery } from '@tanstack/svelte-query';
  import Copy from '~icons/lucide/copy';
  import MessageSquare from '~icons/lucide/message-square';
  import RefreshCw from '~icons/lucide/refresh-cw';
  import { commands, type NextItem, type Reflection, type ReflectionKind } from '../../lib/ipc/bindings';
  import { queryClient } from '../../lib/ipc/query-client';
  import { unwrap } from '../../lib/ipc/unwrap';
  import Button from '../../lib/ui/Button.svelte';
  import ErrorBanner from '../../lib/ui/ErrorBanner.svelte';
  import MarkdownView from '../../lib/ui/MarkdownView.svelte';
  import type { MenuItem } from '../../lib/ui/Menu.svelte';
  import Skeleton from '../../lib/ui/Skeleton.svelte';
  import TextLink from '../../lib/ui/TextLink.svelte';
  import { notify } from '../../lib/ui/toast';
  import { withoutCitations } from './activity';
  import { dismissNextItem, openNextItem } from './next-actions';
  import { dismissHidesHere } from './next-handled';
  import { groupNext } from './next-items';
  import NextGroups from './NextGroups.svelte';
  import {
    aiKeys,
    finishedOptions,
    reflectionOptions,
    reflectionStatusOptions,
    staleOptions,
  } from './queries';
  import { KIND_LABEL, periodEnd, periodLabel } from './reflection-period';
  import { soFarStore } from './reflection-so-far.svelte';
  import {
    askAboutText,
    cascadeProgress,
    quietLine,
    reflectionMarkdown,
    smallPrint,
    soFarLabel,
    STALE_LINE,
    updatedLabel,
  } from './reflection-text';
  import { refreshReflections } from './reflections-events';
  import { useLocalContext } from './reflections-local.svelte';
  import Sources from './Sources.svelte';

  interface Props {
    kind: ReflectionKind;
    start: string;
    /** Whether the period has anything to read: null until that is known. */
    hasRecords: boolean | null;
    /** Ask about this: a new Conversation with the question's start in the box. */
    onask: (text: string) => void;
    /** The rows of the page's ⋯ menu: empty unless a Reflection is kept. */
    items?: MenuItem[];
  }

  let { kind, start, hasRecords, onask, items = $bindable([]) }: Props = $props();

  const local = useLocalContext();
  const reflection = createQuery(() => reflectionOptions(kind, start));
  const status = createQuery(() => reflectionStatusOptions);
  const finishedQuery = createQuery(() => finishedOptions(kind, start, local.context()));
  const data = $derived(reflection.data ?? null);
  const staleQuery = createQuery(() => ({
    ...staleOptions(kind, start, local.context()),
    enabled: data !== null,
  }));

  /** A make or a So far this view started, as `kind:start`. */
  let busy = $state<string | null>(null);
  let problem = $state<string | null>(null);
  /** What Try again does after the problem. */
  let retry = $state<'make' | 'soFar' | null>(null);
  const here = $derived(`${kind}:${start}`);
  const target = $derived(status.data?.state === 'making' ? status.data.target : null);
  /** Made now, by this view or by the loop (a Backlog item or the cascade of another request). */
  const working = $derived(
    busy === here || (target?.kind === kind && target.start_date === start),
  );
  const finished = $derived(finishedQuery.data === true);
  const label = $derived(periodLabel(kind, start));
  const noun = $derived(KIND_LABEL[kind]);
  const stale = $derived(data !== null && staleQuery.data === true);
  const soFar = $derived(soFarStore.get(kind, start));
  const progress = $derived(cascadeProgress(status.data ?? null, kind, start));

  // Another period starts clean: no problem from the one before.
  $effect(() => {
    void here;
    problem = null;
  });

  async function make() {
    const mine = here;
    busy = mine;
    problem = null;
    retry = null;
    try {
      const made = await unwrap(commands.aiReflectionMake(kind, start, local.context()));
      queryClient.setQueryData(aiKeys.reflection(kind, start), made);
      void refreshReflections(queryClient);
    } catch (failure) {
      if (busy === mine) {
        problem = failure instanceof Error ? failure.message : 'Could not make the Reflection.';
        retry = 'make';
      }
    } finally {
      if (busy === mine) busy = null;
    }
  }

  async function reflectSoFar() {
    const mine = here;
    busy = mine;
    problem = null;
    retry = null;
    try {
      const read = await unwrap(commands.aiReflectionSoFar(kind, start, local.context()));
      soFarStore.keep(kind, start, read, Date.now());
    } catch (failure) {
      if (busy === mine) {
        problem = failure instanceof Error ? failure.message : 'Could not reflect on this so far.';
        retry = 'soFar';
      }
    } finally {
      if (busy === mine) busy = null;
    }
  }

  async function copy() {
    if (!data) return;
    try {
      await navigator.clipboard.writeText(reflectionMarkdown(data));
      notify('Reflection copied as Markdown');
    } catch {
      problem = 'Could not copy the Reflection.';
      retry = null;
    }
  }

  $effect(() => {
    items = data
      ? [
          { label: 'Make again', icon: RefreshCw, disabled: working, onselect: () => void make() },
          { label: 'Ask about this', icon: MessageSquare, onselect: () => onask(askAboutText(kind, start)) },
          { label: 'Copy as Markdown', icon: Copy, onselect: () => void copy() },
        ]
      : [];
  });

  function open(item: NextItem) {
    void openNextItem(item, { kind, start });
  }

  /** `HH:MM` on this device's clock: what a So far's actions name it by. */
  const hmOf = (at: number) => {
    const d = new Date(at);
    return `${String(d.getHours()).padStart(2, '0')}:${String(d.getMinutes()).padStart(2, '0')}`;
  };

  const tryAgain = () => (retry === 'soFar' ? void reflectSoFar() : void make());
</script>

{#snippet problemLine()}
  <p role="alert" class="text-sm text-danger">
    {problem}
    {#if retry}
      <TextLink class="font-semibold underline underline-offset-2" onclick={tryAgain}>Try again</TextLink>
    {/if}
  </p>
{/snippet}

{#snippet document(read: Reflection, isSoFar: boolean)}
  {@const when =
    isSoFar && soFar
      ? soFarLabel(soFar.at, local.timeFormat)
      : updatedLabel(read.first_made_at, read.made_at)}
  <article class="flex flex-col gap-5" aria-busy={working}>
    <p
      data-user-text
      class="font-content text-2xl leading-snug text-ink"
      style="font-weight: var(--display-weight)"
    >
      {read.verdict}
    </p>
    <div class={working ? 'opacity-60' : ''}>
      <MarkdownView source={withoutCitations(read.body)} />
    </div>
    {#if read.next.length > 0}
      {@const groups = groupNext(read.next)}
      <section class="flex flex-col gap-2" aria-label="Next">
        <h3 class="font-content font-(weight:--display-weight) text-ink">Next</h3>
        <NextGroups
          {groups}
          onopen={open}
          ondismiss={(item) => void dismissNextItem(item, local.today)}
          canDismiss={(item) =>
            !isSoFar && dismissHidesHere(item, periodEnd(kind, start), local.today)}
          context={{
            kind,
            start,
            soFarAt: isSoFar && soFar ? hmOf(soFar.at) : null,
            today: local.today,
          }}
        />
      </section>
    {/if}
    <Sources sources={read.sources} />
    <p class="text-xs text-muted">
      {smallPrint({
        working: working ? (progress ?? 'Reflecting again…') : null,
        when,
        model: read.model,
        provider: read.provider_name,
      })}{#if isSoFar}{' · '}<TextLink
          class="font-semibold underline underline-offset-2"
          disabled={working}
          onclick={() => void reflectSoFar()}>Refresh</TextLink
        >{/if}
    </p>
  </article>
{/snippet}

{#if reflection.isError}
  <ErrorBanner error={reflection.error} onretry={() => void reflection.refetch()} />
{:else if reflection.isPending}
  <Skeleton class="h-24 w-full" />
{:else if data}
  <div class="flex flex-col gap-4">
    {#if stale}
      <p class="text-sm text-muted" role="status">
        {STALE_LINE} ·
        <TextLink
          class="font-semibold underline underline-offset-2"
          disabled={working}
          onclick={() => void make()}>Make again</TextLink
        >
      </p>
    {/if}
    {@render document(data, false)}
    {#if problem}{@render problemLine()}{/if}
  </div>
{:else if working && (finished || !soFar)}
  <p class="text-sm text-muted" aria-busy="true" role="status">{progress ?? `Reflecting on ${label}…`}</p>
{:else if finished}
  {#if hasRecords === false}
    <p class="font-content text-muted">{quietLine(kind)}</p>
  {:else}
    <div class="flex flex-col items-start gap-3">
      <p class="font-content text-muted">There is no Reflection for this {noun} yet.</p>
      <Button variant="primary" onclick={() => void make()}>Make a Reflection</Button>
      {#if problem}{@render problemLine()}{/if}
    </div>
  {/if}
{:else if soFar}
  <div class="flex flex-col gap-4">
    {@render document(soFar.reflection, true)}
    {#if problem}{@render problemLine()}{/if}
  </div>
{:else if hasRecords === false}
  <p class="font-content text-muted">Nothing has been written or done in this {noun} yet.</p>
{:else}
  <div class="flex flex-col items-start gap-3">
    <p class="font-content text-muted">
      This {noun} is not over yet. Its Reflection is made once it ends.
    </p>
    <Button variant="secondary" disabled={finishedQuery.isPending} onclick={() => void reflectSoFar()}
      >Reflect so far</Button
    >
    {#if problem}{@render problemLine()}{/if}
  </div>
{/if}
