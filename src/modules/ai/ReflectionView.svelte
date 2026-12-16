<!--
  ReflectionView: one Reflection as a document: the period with a pager (‹ Tue 15 Dec ›), the verdict
  in a sentence, the body in the serif answer style, Next, Sources as chips and small print (Updated
  ‹day›, Model · Provider). A finished period with none offers to make it. ⋯ holds Make again, Ask
  about this and Copy as Markdown; a Reflection is never deleted.
-->
<script lang="ts">
  import { createQuery } from '@tanstack/svelte-query';
  import ArrowLeft from '~icons/lucide/arrow-left';
  import ChevronLeft from '~icons/lucide/chevron-left';
  import ChevronRight from '~icons/lucide/chevron-right';
  import Copy from '~icons/lucide/copy';
  import Ellipsis from '~icons/lucide/ellipsis';
  import MessageSquare from '~icons/lucide/message-square';
  import RefreshCw from '~icons/lucide/refresh-cw';
  import { commands, type NextItem, type ReflectionKind } from '../../lib/ipc/bindings';
  import { queryClient } from '../../lib/ipc/query-client';
  import { unwrap } from '../../lib/ipc/unwrap';
  import Button from '../../lib/ui/Button.svelte';
  import TextLink from '../../lib/ui/TextLink.svelte';
  import ErrorBanner from '../../lib/ui/ErrorBanner.svelte';
  import IconButton from '../../lib/ui/IconButton.svelte';
  import MarkdownView from '../../lib/ui/MarkdownView.svelte';
  import type { MenuItem } from '../../lib/ui/Menu.svelte';
  import Skeleton from '../../lib/ui/Skeleton.svelte';
  import { notify } from '../../lib/ui/toast';
  import ActionMenu from './ActionMenu.svelte';
  import { withoutCitations } from './activity';
  import { openNextItem } from './next-actions';
  import { groupNext } from './next-items';
  import NextGroups from './NextGroups.svelte';
  import { aiKeys, finishedOptions, reflectionOptions, reflectionStatusOptions } from './queries';
  import {
    canStepForward,
    KIND_GROUP_LABEL,
    periodLabel,
    stepPeriod,
  } from './reflection-period';
  import { askAboutText, reflectionMarkdown, updatedLabel } from './reflection-text';
  import { useLocalContext } from './reflections-local.svelte';
  import Sources from './Sources.svelte';

  interface Props {
    kind: ReflectionKind;
    start: string;
    /** Goes to another period of the same kind. */
    onperiod: (start: string) => void;
    /** Back to the list. */
    onlist: () => void;
    /** Ask about this: a new Conversation with the question's start in the box. */
    onask: (text: string) => void;
  }

  let { kind, start, onperiod, onlist, onask }: Props = $props();

  const local = useLocalContext();
  const reflection = createQuery(() => reflectionOptions(kind, start));
  const status = createQuery(() => reflectionStatusOptions);
  const data = $derived(reflection.data ?? null);

  let menuOpen = $state(false);
  let menuButton = $state<HTMLButtonElement | null>(null);
  /** A make this page started, as `kind:start`; its text is the progress line. */
  let making = $state<string | null>(null);
  let problem = $state<string | null>(null);
  /** The problem came from making, so Try again makes again. */
  let retryable = $state(false);
  const here = $derived(`${kind}:${start}`);
  /** Made now, by this page or by the loop, so a quiet progress line shows. */
  const working = $derived(
    making === here ||
      (status.data?.state === 'making' &&
        status.data.kind === kind &&
        status.data.start_date === start),
  );
  const finishedQuery = createQuery(() => finishedOptions(kind, start, local.context()));
  const finished = $derived(finishedQuery.data === true);
  const forward = $derived(canStepForward(kind, start, local.today, local.weekStart));
  const label = $derived(periodLabel(kind, start));
  const noun = $derived(KIND_GROUP_LABEL[kind].slice(0, -1));
  const groups = $derived(groupNext(data?.next ?? []));
  const updated = $derived(data ? updatedLabel(data.first_made_at, data.made_at) : null);

  // Another period starts clean: no stale error from the one before.
  $effect(() => {
    void here;
    problem = null;
  });

  async function make() {
    const target = here;
    making = target;
    problem = null;
    retryable = false;
    try {
      const made = await unwrap(commands.aiReflectionMake(kind, start, local.context()));
      queryClient.setQueryData(aiKeys.reflection(kind, start), made);
      void queryClient.invalidateQueries({ queryKey: aiKeys.reflections });
    } catch (failure) {
      if (making === target) {
        problem = failure instanceof Error ? failure.message : 'Could not make the Reflection.';
        retryable = true;
      }
    } finally {
      if (making === target) making = null;
    }
  }

  async function copy() {
    if (!data) return;
    try {
      await navigator.clipboard.writeText(reflectionMarkdown(data));
      notify('Reflection copied as Markdown');
    } catch {
      problem = 'Could not copy the Reflection.';
      retryable = false;
    }
  }

  const items = $derived<MenuItem[]>(
    data
      ? [
          { label: 'Make again', icon: RefreshCw, disabled: working, onselect: () => void make() },
          { label: 'Ask about this', icon: MessageSquare, onselect: () => onask(askAboutText(kind, start)) },
          { label: 'Copy as Markdown', icon: Copy, onselect: () => void copy() },
        ]
      : [],
  );

  function open(item: NextItem) {
    void openNextItem(item, { kind, start });
  }
</script>

{#snippet problemLine()}
  <p role="alert" class="text-sm text-danger">
    {problem}
    {#if retryable}
      <TextLink class="font-semibold underline underline-offset-2" onclick={() => void make()}
        >Try again</TextLink
      >
    {/if}
  </p>
{/snippet}

<div class="mx-auto flex w-full max-w-(--page-width) flex-col gap-5">
  <div class="flex items-center justify-between gap-2">
    <Button variant="ghost" size="sm" class="-ml-2" onclick={onlist}>
      <ArrowLeft class="size-3.5" /> Reflections
    </Button>
    {#if data}
      <IconButton
        icon={Ellipsis}
        label="Reflection menu"
        class="phone:size-11"
        bind:ref={menuButton}
        onclick={() => (menuOpen = true)}
      />
    {/if}
  </div>

  <div class="flex items-center justify-center gap-1">
    <IconButton
      icon={ChevronLeft}
      label="Previous {noun}"
      variant="ghost"
      class="phone:size-11"
      onclick={() => onperiod(stepPeriod(kind, start, -1))}
    />
    <h2 class="min-w-32 text-center font-content text-base font-medium text-ink" aria-live="polite">{label}</h2>
    <IconButton
      icon={ChevronRight}
      label="Next {noun}"
      variant="ghost"
      class="phone:size-11"
      disabled={!forward}
      onclick={() => onperiod(stepPeriod(kind, start, 1))}
    />
  </div>

  {#if reflection.isError}
    <ErrorBanner error={reflection.error} onretry={() => void reflection.refetch()} />
  {:else if reflection.isPending}
    <Skeleton class="h-24 w-full" />
  {:else if data}
    <article class="flex flex-col gap-5" aria-busy={working}>
      <p
        data-user-text
        class="font-content text-2xl leading-snug text-ink"
        style="font-weight: var(--display-weight)"
      >
        {data.verdict}
      </p>
      <div class={working ? 'opacity-60' : ''}>
        <MarkdownView source={withoutCitations(data.body)} />
      </div>
      {#if groups.length > 0}
        <section class="flex flex-col gap-2" aria-label="Next">
          <h3 class="font-content font-(weight:--display-weight) text-ink">Next</h3>
          <NextGroups {groups} onopen={open} />
        </section>
      {/if}
      <Sources sources={data.sources} />
      <p class="text-xs text-muted">
        {#if working}Reflecting again… · {/if}{#if updated}{updated} · {/if}{data.model} · {data.provider_name}
      </p>
    </article>
    {#if problem}{@render problemLine()}{/if}
  {:else if working}
    <p class="text-sm text-muted" aria-busy="true" role="status">Reflecting on {label}…</p>
  {:else if finished}
    <div class="flex flex-col items-start gap-3">
      <p class="font-content text-muted">There is no Reflection for this {noun} yet.</p>
      <Button variant="primary" onclick={() => void make()}>Make a Reflection</Button>
      {#if problem}{@render problemLine()}{/if}
    </div>
  {:else}
    <p class="font-content text-muted">This {noun} is not over yet. Its Reflection is made once it ends.</p>
  {/if}
</div>

<ActionMenu bind:open={menuOpen} anchor={menuButton} {items} label="Reflection" />
