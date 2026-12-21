<!-- HomePage (H1): greeting card, clock tile and the cards of enabled Modules (given the shell's context). -->
<script lang="ts">
  import { createQuery } from '@tanstack/svelte-query';
  import Sparkles from '~icons/lucide/sparkles';
  import { enteringList } from '../../lib/enter-list';
  import { usePageSlot } from '../../lib/router';
  import { rowStops } from '../../lib/row-stops';
  import { readCore } from '../../lib/settings/core';
  import { appInfoQuery, settingsQuery } from '../../lib/settings/queries';
  import { clock } from '../../lib/time/clock.svelte';
  import Card from '../../lib/ui/Card.svelte';
  import PageHeader from '../../lib/ui/PageHeader.svelte';
  import { revealInScroller } from '../../lib/ui/reveal';
  import EmptyState from '../../lib/ui/EmptyState.svelte';
  import { homeCards } from '../../shell/enabled-modules';
  import { useEnabledModules } from '../../shell/enabled.svelte';
  import { moduleContext } from '../../shell/module-context';
  import ClockTile from './ClockTile.svelte';
  import GreetingCard from './GreetingCard.svelte';
  import { homeName } from './greeting-name';

  const settings = createQuery(() => settingsQuery);
  const info = createQuery(() => appInfoQuery);
  const core = $derived(readCore(settings.data?.values));
  const name = $derived(homeName(core.displayName, info.data?.os_first_name));

  $effect(() => clock.subscribe());

  const enabled = useEnabledModules();
  const cards = $derived(homeCards(enabled.list));

  const slot = usePageSlot();
  /** ↑ or ↓ with nothing focused lands on the first card. */
  function onkeydown(e: KeyboardEvent) {
    if (!slot.active || !enteringList(e)) return;
    const first = document.querySelector<HTMLElement>('[data-row-group="home-card"]');
    if (!first) return;
    e.preventDefault();
    first.focus({ preventScroll: true });
    revealInScroller(first);
  }
</script>

<svelte:window {onkeydown} />

<div data-home data-page-scroller="home" class="selectable h-full overflow-y-auto px-(--pad) pt-(--page-top) pb-(--pad)">
  <PageHeader title="Home" moduleActions />
  <div class="page-column flex flex-col gap-(--gap)">
    <div class="grid grid-cols-1 items-stretch gap-(--gap) min-[720px]:grid-cols-[1.4fr_1fr]">
      <GreetingCard now={clock.now} {name} dateFormat={core.dateFormat} />
      <ClockTile now={clock.now} format={core.timeFormat} />
    </div>
    {#each cards as c (c.id)}
      {#await c.load() then card}
        <!-- Each card is one stop for ↑ ↓ (a bare page lands on the first); Tab keeps reaching what is inside. -->
        <div
          class="rounded-md"
          data-row-home
          {@attach rowStops({ group: 'home-card', tab: false, walk: { scope: '[data-home]' } })}
        >
          <card.default ctx={moduleContext} />
        </div>
      {/await}
    {:else}
      <Card>
        <EmptyState
          icon={Sparkles}
          title="Your Modules will live here"
          description="Cards from your Modules will show up on Home."
        />
      </Card>
    {/each}
  </div>
</div>
