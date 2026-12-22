<!--
  Tooltip: 600ms delay (N12-B / N17-A), shows the shortcut as Kbd (N16-A); `tone="inverse"` is a dark pill with the key as plain text.
  The trigger snippet receives `props` to spread onto the element that should open it.
-->
<script lang="ts">
  import { Tooltip } from 'bits-ui';
  import type { Snippet } from 'svelte';
  import { viewport } from '../viewport.svelte';
  import Kbd from './Kbd.svelte';
  import { focusOpenAllowedFor, shownShortcut, tooltipAllowedNow, trackPointerType } from './tooltip-gate';

  interface Props {
    label: string;
    shortcut?: string;
    side?: 'top' | 'right' | 'bottom' | 'left';
    /** `inverse`: a dark pill on the inverse surface (the sidebar's "Go to ..."), else the popover surface. */
    tone?: 'pop' | 'inverse';
    trigger: Snippet<[{ props: Record<string, unknown> }]>;
  }
  let { label, shortcut, side = 'top', tone = 'pop', trigger }: Props = $props();

  // A tap focuses the button, which would open the tooltip: ignore opens that follow touch.
  // Focus restored by code (a Menu or Sheet closing) must not open it either: a focus-caused open
  // needs :focus-visible and a keyboard as the last input. Hover opens are untouched.
  trackPointerType();
  let suppressed = $state(false);
  function blockedNow(): boolean {
    if (!tooltipAllowedNow()) return true;
    const el = document.activeElement;
    if (!el?.hasAttribute('data-tooltip-trigger') || el.matches(':hover')) return false;
    return !focusOpenAllowedFor(el);
  }
  const hint = $derived(shownShortcut(shortcut, viewport.isPhone));
</script>

<Tooltip.Root delayDuration={600} onOpenChange={(o) => (suppressed = o && blockedNow())}>
  <Tooltip.Trigger>
    {#snippet child({ props })}
      {@render trigger({ props })}
    {/snippet}
  </Tooltip.Trigger>
  {#if !suppressed}
    <Tooltip.Portal>
      <Tooltip.Content
        {side}
        sideOffset={6}
        class="z-50 flex items-center gap-2 rounded-sm px-2 py-1 text-xs
          {tone === 'inverse' ? 'bg-inverse text-on-inverse shadow-pop' : 'bg-pop text-ink shadow-pop'}"
      >
        {label}
        {#if hint}
          {#if tone === 'inverse'}<span class="font-mono text-inverse-muted">{hint}</span>{:else}<Kbd keys={hint} />{/if}
        {/if}
      </Tooltip.Content>
    </Tooltip.Portal>
  {/if}
</Tooltip.Root>
