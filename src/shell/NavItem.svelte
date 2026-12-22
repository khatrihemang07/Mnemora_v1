<!--
  NavItem: sidebar row. The active row is a tinted pill with its icon and label in the accent colour;
  its count is a plain number at the right edge. A Module row has a 600ms tooltip "Go to <Module>"
  with its key (N17-A); in the rail the row shows only the icon.
-->
<script lang="ts">
  import type { Component } from 'svelte';
  import type { ModuleManifest } from '../lib/router';
  import Kbd from '../lib/ui/Kbd.svelte';
  import Tooltip from '../lib/ui/Tooltip.svelte';
  import ModuleBadge from './ModuleBadge.svelte';
  import { goToLabel } from './nav-look';

  interface Props {
    label: string;
    icon: Component<{ class?: string }>;
    rail: boolean;
    href?: string;
    active?: boolean;
    shortcut?: string;
    /** The Module's jump key ("⌥H"): shown in the row's tooltip only, as the full row shows no key. */
    keyHint?: string;
    accentVar?: string;
    /** The Module whose badge (a count) the row shows, if it has one. */
    badgeOf?: ModuleManifest;
    onclick?: (e: MouseEvent) => void;
  }
  let {
    label,
    icon: Icon,
    rail,
    href,
    active = false,
    shortcut,
    keyHint,
    accentVar,
    badgeOf,
    onclick,
  }: Props = $props();

  const cls = $derived(
    `flex h-(--row) min-h-8 w-full cursor-pointer items-center gap-2.5 rounded-sm text-left transition-colors duration-(--dur) ease-out hover:bg-hover
     ${rail ? 'justify-center' : 'px-2.5'} ${active ? 'bg-accent-soft font-semibold text-accent' : 'text-ink'}`,
  );
</script>

{#snippet row(extra: Record<string, unknown>)}
  {#if href}
    <a
      {href}
      {...extra}
      class={cls}
      aria-label={rail ? label : undefined}
      aria-current={active ? 'page' : undefined}
      {onclick}
    >
      {@render inner()}
    </a>
  {:else}
    <button type="button" {...extra} class={cls} aria-label={rail ? label : undefined} {onclick}>
      {@render inner()}
    </button>
  {/if}
{/snippet}

{#snippet inner()}
  <span
    style:color={active ? 'var(--accent)' : accentVar ? `var(${accentVar})` : 'var(--muted)'}
    class="relative grid shrink-0 place-items-center"
  >
    <Icon class="size-[1.15rem]" />
    {#if rail && badgeOf?.useBadge}<ModuleBadge manifest={badgeOf} placement="corner" />{/if}
  </span>
  {#if !rail}
    <span class="min-w-0 flex-1 truncate font-content">{label}</span>
    {#if badgeOf?.useBadge}<ModuleBadge manifest={badgeOf} placement="inline" />{/if}
    {#if shortcut}<Kbd keys={shortcut} />{/if}
  {/if}
{/snippet}

{#if rail || keyHint}
  <Tooltip
    label={keyHint ? goToLabel(label) : label}
    shortcut={keyHint ?? shortcut}
    side="right"
    tone="inverse"
  >
    {#snippet trigger({ props })}{@render row(props)}{/snippet}
  </Tooltip>
{:else}
  {@render row({})}
{/if}
