<!--
  SettingsLayout (N18-A): section nav + panel on desktop; on the phone a stacked list
  that drills into one section with a Back button.
-->
<script lang="ts">
  import type { Component, Snippet } from 'svelte';
  import ChevronLeft from '~icons/lucide/chevron-left';
  import ChevronRight from '~icons/lucide/chevron-right';
  import PageHeader from './PageHeader.svelte';
  import { viewport } from '../viewport.svelte';
  import { isMobileOs } from '../platform';
  import { rovingIndex } from '../roving';
  import { defaultWheelBlocked, wheelPager } from '../wheel-pager';

  interface Section {
    id: string;
    label: string;
    icon: Component<{ class?: string }>;
  }
  interface Props {
    sections: Section[];
    active: string | null;
    onselect: (id: string | null) => void;
    children: Snippet;
    footer?: Snippet;
  }
  let { sections, active, onselect, children, footer }: Props = $props();

  const current = $derived(sections.find((s) => s.id === active));

  let column = $state<HTMLElement | null>(null);
  const at = () => sections.findIndex((s) => s.id === active);
  // A two-finger sideways swipe on the panel drags it with the fingers and slides to the next or
  // previous section (the order of the nav).
  const trackpad = wheelPager({
    axis: 'x',
    surface: () => column,
    neighbours: () => ({ prev: at() > 0, next: at() >= 0 && at() < sections.length - 1 }),
    onstep: (step) => {
      const to = sections[at() + step];
      if (to) onselect(to.id);
    },
    blocked: defaultWheelBlocked,
  });

  /** ↑ ↓ walk the section buttons of the desktop nav and select as they go (the current one is where a bare page lands). */
  function onnavkeydown(e: KeyboardEvent) {
    if (e.altKey || e.metaKey || e.ctrlKey || e.shiftKey || e.target instanceof HTMLInputElement) return;
    const nav = e.currentTarget as HTMLElement;
    const buttons = [...nav.querySelectorAll<HTMLElement>('button')];
    const next = rovingIndex(buttons.length, buttons.indexOf(e.target as HTMLElement), e.key);
    if (next === null || (e.key !== 'ArrowUp' && e.key !== 'ArrowDown')) return;
    e.preventDefault();
    // As Tabs do: moving the focus selects, so the panel follows the arrow.
    buttons[next]?.focus();
    buttons[next]?.click();
  }
</script>

{#snippet navItem(s: Section, isPhone: boolean)}
  <button
    type="button"
    onclick={() => onselect(s.id)}
    aria-current={active === s.id ? 'page' : undefined}
    class="flex h-(--row) min-h-9 w-full cursor-pointer items-center gap-2.5 rounded-sm px-3 text-left transition-colors duration-(--dur) ease-out hover:bg-hover
      {active === s.id && !isPhone ? 'bg-active font-semibold text-ink' : 'text-ink'}"
  >
    <s.icon class="size-4 text-muted" />
    <span class="flex-1 font-content">{s.label}</span>
    {#if isPhone}<ChevronRight class="size-4 text-faint" />{/if}
  </button>
{/snippet}

<div class="relative flex h-full min-h-0">
  {#if viewport.isPhone}
    <div data-page-scroller="settings:{active ?? ''}" class="selectable h-full w-full overflow-y-auto p-(--pad) pb-24">
      {#if current}
        <button
          type="button"
          onclick={() => onselect(null)}
          class="mb-3 -ml-1 inline-flex h-9 cursor-pointer items-center gap-1 rounded-sm px-2 text-muted hover:bg-hover hover:text-ink"
        >
          <ChevronLeft class="size-4" /> Settings
        </button>
        {@render children()}
      {:else}
        <PageHeader title="Settings" />
        <nav aria-label="Settings sections" class="rounded-md border border-line bg-surface p-1">
          {#each sections as s (s.id)}{@render navItem(s, true)}{/each}
        </nav>
      {/if}
    </div>
  {:else}
    <PageHeader title="Settings" />
    <!-- svelte-ignore a11y_no_noninteractive_element_interactions -- arrow keys walk the section buttons inside -->
    <nav
      aria-label="Settings sections"
      data-settings-nav
      onkeydown={onnavkeydown}
      class="w-52 shrink-0 overflow-y-auto border-r border-line p-3"
    >
      {#each sections as s (s.id)}{@render navItem(s, false)}{/each}
    </nav>
    <div
      data-page-scroller="settings:{active ?? ''}"
      class="selectable min-w-0 flex-1 overflow-y-auto px-(--pad) pt-(--page-top) pb-24"
      {@attach isMobileOs ? undefined : trackpad}
    >
      <div bind:this={column} class="page-column">{@render children()}</div>
    </div>
  {/if}
  {@render footer?.()}
</div>
