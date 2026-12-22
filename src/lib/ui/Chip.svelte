<!--
  Chip: a small pill button that opens a picker, e.g. the date chip "Today ▾". Shows an optional icon
  before its label and a chevron after. `tone="warm"` tints it with `hue` (a Module hue token name,
  e.g. `--hue-journal`) to say "not the default". `chevron={false}` drops the chevron for a chip that
  takes a filter off (an × icon) rather than opening a picker. `boxed` is the desktop capture chip
  (outlined, no chevron), which takes an `onclear` × once set. `square` is the phone Quick add card's chip: a 32px rounded rectangle with a 20px icon, 14px regular label and no chevron. Bind `ref` to anchor a popover to it. On a phone a chip with
  `aria-expanded="true"` stays lit, so it shows what opened the menu or sheet.
-->
<script lang="ts">
  import type { Component, Snippet } from 'svelte';
  import type { HTMLButtonAttributes } from 'svelte/elements';
  import ChevronDown from '~icons/lucide/chevron-down';
  import X from '~icons/lucide/x';

  interface Props extends Omit<HTMLButtonAttributes, 'children'> {
    icon?: Component<{ class?: string }>;
    tone?: 'plain' | 'warm';
    hue?: string;
    ref?: HTMLButtonElement | null;
    chevron?: boolean;
    square?: boolean;
    /** The desktop capture chip: a 28px outlined box, radius 6, no chevron. */
    boxed?: boolean;
    /** A set boxed chip: an × beside it that unsets it (`clearLabel` names that button). */
    onclear?: () => void;
    clearLabel?: string;
    children: Snippet;
  }
  let {
    icon: Icon,
    tone = 'plain',
    hue = '--accent',
    ref = $bindable(null),
    chevron = true,
    square = false,
    boxed = false,
    onclear,
    clearLabel = 'Clear',
    children,
    class: cls = '',
    ...rest
  }: Props = $props();
</script>

{#snippet main(look: string)}
  <button
    bind:this={ref}
    type="button"
    style="--chip-hue: var({hue})"
    class="inline-flex cursor-pointer items-center whitespace-nowrap select-none {look}
      transition-[transform,background-color,border-color] duration-(--dur) ease-out active:scale-[0.96]
      disabled:cursor-default disabled:opacity-60 disabled:active:scale-100 phone:aria-expanded:lit"
    {...rest}
  >
    {#if Icon}<Icon class={square ? 'size-5' : 'size-3.5'} />{/if}
    {@render children()}
    {#if chevron && !square && !boxed}<ChevronDown class="size-3 opacity-70" />{/if}
  </button>
{/snippet}

{#if boxed}
  <span class="inline-flex h-7 items-center overflow-hidden rounded-[6px] border border-line-strong {cls}">
    {@render main(`h-full gap-1 px-2 text-xs font-medium text-muted hover:bg-hover ${onclear ? 'pr-1' : ''}`)}
    {#if onclear}
      <button
        type="button"
        aria-label={clearLabel}
        onpointerdown={rest.onpointerdown}
        onclick={onclear}
        class="grid h-full w-6 cursor-pointer place-items-center text-faint hover:bg-hover hover:text-ink"
      >
        <X class="size-3.5" />
      </button>
    {/if}
  </span>
{:else}
  {@render main(
    `${square ? 'h-8 gap-2 rounded-sm border pr-2 pl-3 text-sm' : 'gap-1.5 rounded-full border px-2.5 py-1 text-xs font-semibold'} ${
      tone === 'warm'
        ? 'border-transparent bg-[color-mix(in_oklch,var(--chip-hue)_24%,transparent)] text-[color-mix(in_oklab,var(--chip-hue)_65%,var(--ink))]'
        : 'border-line-strong bg-surface-2 text-ink hover:border-faint'
    } ${cls}`,
  )}
{/if}
