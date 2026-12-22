<!--
  QuickAddFloat: the Mac and web Quick add card. It floats at the top of the column under the page
  title, over the list, with no scrim: the list still scrolls under it. Not modal, but a `dialog`, so
  bare keys stay quiet and a ⌥ jump leaves its focus alone. Clicking away and Esc are the capture
  box's (it asks about a draft). It goes with a fade and a 10px drift, at once under Reduce motion,
  and hands focus back to what had it in the page.
-->
<script lang="ts">
  import type { Snippet } from 'svelte';
  import { cubicOut } from 'svelte/easing';
  import { fly } from 'svelte/transition';
  import { prefersReducedMotion } from '../../lib/ui/reduced-motion';
  import { floatingPlacement } from './quick-add-float';

  let { children, onescape }: { children: Snippet; onescape: () => void } = $props();

  const DRIFT_PX = 10;
  const FADE_MS = 160;

  const opener = document.activeElement;
  let card = $state<HTMLElement | null>(null);

  function measure() {
    const area = document.querySelector('main');
    const main = area?.getBoundingClientRect() ?? { left: 0, top: 0, width: window.innerWidth };
    const title = area?.querySelector<HTMLElement>('[data-page-title]');
    const box = title?.getBoundingClientRect();
    const floor = title?.closest('[data-task-scope]')?.getBoundingClientRect().top ?? main.top;
    return floatingPlacement(main, box ? { left: box.left, bottom: box.bottom, floor } : null);
  }
  let at = $state.raw(measure());

  // The sidebar folding or being dragged resizes the page area (and the column in it) with the window
  // unchanged, so their sizes are watched rather than the window's.
  $effect(() => {
    const area = document.querySelector('main');
    if (!area) return;
    const watch = new ResizeObserver(() => (at = measure()));
    watch.observe(area);
    const title = area.querySelector('[data-page-title]');
    if (title) watch.observe(title);
    return () => watch.disconnect();
  });

  function leaving() {
    if (!card) return;
    const held = card.contains(document.activeElement);
    // Nothing more can be typed or pressed while it fades.
    card.inert = true;
    if (held && opener instanceof HTMLElement && opener.isConnected && opener.closest('main')) {
      opener.focus({ preventScroll: true });
    }
  }

  function onkeydown(e: KeyboardEvent) {
    if (e.key !== 'Escape' || e.defaultPrevented) return;
    e.preventDefault();
    onescape();
  }

  /** A press on the card's own surface must not blur the title, which would count as clicking away. */
  function onmousedown(e: MouseEvent) {
    if (!(e.target as Element).closest('textarea, input, button')) e.preventDefault();
  }
</script>

<div
  bind:this={card}
  role="dialog"
  aria-label="Quick add"
  tabindex="-1"
  class="fixed z-30 rounded-md border border-line-strong bg-pop px-3 py-4 shadow-pop"
  style:left="{at.left}px"
  style:top="{at.top}px"
  style:width="{at.width}px"
  out:fly|global={{ y: DRIFT_PX, duration: prefersReducedMotion() ? 0 : FADE_MS, easing: cubicOut }}
  onoutrostart={leaving}
  {onkeydown}
  {onmousedown}
>
  {@render children()}
</div>
