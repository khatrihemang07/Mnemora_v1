<!--
  QuickAddCard: the phone's Quick add, a compact card docked just above the on-screen keyboard
  (not a Sheet: it never drags, has no grab pill and no full-height state). A scrim dims the list; a
  tap on it, Android Back, the keyboard being put away (with no menu or picker up) or a swipe down on
  the card closes it, each asking first through `canClose` when there is a draft. The card slides up
  and fades in as the keyboard rises, and out again on close. `children` gets the tallest the title
  field may grow, 40% of the screen above the keyboard (quick-add-card.ts), so the card never
  covers the status bar and the buttons stay visible.
-->
<script lang="ts">
  import { type Snippet, untrack } from 'svelte';
  import { keyboard } from '../../lib/keyboard.svelte';
  import { closeOnBack } from '../../lib/router/back-button.svelte';
  import { prefersReducedMotion } from '../../lib/ui/reduced-motion';
  import { createVelocity } from '../../lib/ui/sheet-drag';
  import { openSheets } from '../../lib/ui/sheet-open.svelte';
  import { cardMaxHeight, swipeCloses } from './quick-add-card';

  /** How long the keyboard may take to come back after a menu or picker before the card drops (ms). */
  const DROP_AFTER_MS = 600;

  interface Props {
    onclose: () => void;
    /** Asked before every close; false keeps the card open (a draft, answered "Keep editing"). */
    canClose: () => boolean | Promise<boolean>;
    /** A menu or picker is up: the keyboard going away then does not close the card. */
    pickerOpen: () => boolean;
    children: Snippet<[number]>;
  }
  let { onclose, canClose, pickerOpen, children }: Props = $props();

  // The keyboard going away (a menu or picker took focus, the draft dialog is asking) leaves the card where the
  // keyboard was, so it is not stranded low; it moves again when the keyboard comes back.
  let heldKb = $state(0);
  $effect(() => {
    if (keyboard.open && keyboard.inset > 0) heldKb = keyboard.inset;
  });
  const kb = $derived(heldKb);
  // With no menu or picker up and the keyboard still away (Back put it down first), there is nothing to
  // hold the place for: the card goes to the bottom instead of floating mid-screen.
  $effect(() => {
    if (keyboard.open || pickerOpen()) return;
    const timer = setTimeout(() => (heldKb = 0), DROP_AFTER_MS);
    return () => clearTimeout(timer);
  });
  const maxHeight = $derived(cardMaxHeight(typeof window === 'undefined' ? 800 : window.innerHeight, kb));
  const ms = () => (prefersReducedMotion() ? 0 : 220);

  let shown = $state(false);
  let dragY = $state(0);
  let dragging = $state(false);
  let asking = false;

  $effect(() => {
    const frame = requestAnimationFrame(() => (shown = true));
    return () => cancelAnimationFrame(frame);
  });

  // The toast host moves out of the way while the card is up.
  $effect(() => {
    untrack(() => (openSheets.count += 1));
    return () => {
      openSheets.count -= 1;
    };
  });

  async function requestClose() {
    if (asking) return;
    asking = true;
    // A swiped card goes back to its place first, so a draft question never leaves it hanging low.
    dragY = 0;
    try {
      if (!(await canClose())) return;
      shown = false;
      await new Promise((r) => setTimeout(r, ms()));
      onclose();
    } finally {
      asking = false;
    }
  }

  closeOnBack(() => true, () => void requestClose());

  // The keyboard put away (Gboard's chevron) takes the card with it, unless a menu or picker caused it.
  let keyboardWas = false;
  $effect(() => {
    const open = keyboard.open;
    const was = untrack(() => keyboardWas);
    keyboardWas = open;
    if (!was || open) return;
    const timer = setTimeout(() => {
      if (!keyboard.open && !pickerOpen()) void requestClose();
    }, 180);
    return () => clearTimeout(timer);
  });

  // A touch on the card's own padding must not take focus from the title: the keyboard would go and take the card with it.
  function keepFocus(e: Event) {
    if (!(e.target instanceof Element && e.target.closest('textarea, input, button, a, [role="menuitem"], [role="option"]'))) e.preventDefault();
  }

  // A swipe down on the card (not on the title field, which scrolls its own text) closes it.
  let card = $state<HTMLElement | null>(null);
  // Not passive (Svelte's `ontouchmove` is): a drag down must stop the page and the card's boxes from panning.
  $effect(() => {
    const el = card;
    if (!el) return;
    el.addEventListener('touchmove', ontouchmove, { passive: false });
    return () => el.removeEventListener('touchmove', ontouchmove);
  });
  const velocity = createVelocity();
  let startY = 0;
  let tracking: 'maybe' | 'yes' | 'no' = 'no';
  function ontouchstart(e: TouchEvent) {
    const t = e.touches[0];
    if (e.touches.length !== 1 || !t) return;
    tracking = e.target instanceof Element && e.target.closest('textarea, input, [role="menu"]') ? 'no' : 'maybe';
    startY = t.clientY;
    velocity.reset();
    velocity.push(t.clientY, performance.now());
  }
  function ontouchmove(e: TouchEvent) {
    const t = e.touches[0];
    if (!t || tracking === 'no') return;
    const dy = t.clientY - startY;
    if (tracking === 'maybe') {
      if (Math.abs(dy) < 6) return;
      tracking = dy > 0 ? 'yes' : 'no';
      if (tracking === 'no') return;
      dragging = true;
    }
    if (e.cancelable) e.preventDefault();
    dragY = Math.max(0, dy);
    velocity.push(t.clientY, performance.now());
  }
  function ontouchend() {
    if (tracking !== 'yes') return;
    tracking = 'no';
    dragging = false;
    if (swipeCloses({ dy: dragY, velocity: velocity.speed() })) void requestClose();
    else dragY = 0;
  }
</script>

<div data-editor-popup class="fixed inset-0 z-50">
  <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
  <div
    class="absolute inset-0 bg-scrim transition-opacity ease-out {shown ? 'opacity-100' : 'opacity-0'}"
    style:transition-duration="{ms()}ms"
    onclick={() => void requestClose()}
  ></div>
  <div
    role="dialog"
    aria-label="Quick add"
    tabindex="-1"
    bind:this={card}
    onpointerdown={keepFocus}
    onmousedown={keepFocus}
    {ontouchstart}
    ontouchend={ontouchend}
    ontouchcancel={ontouchend}
    style:bottom="calc({kb}px + {kb > 0 ? '0px' : 'env(safe-area-inset-bottom)'})"
    style:transform="translateY({shown ? dragY : 60}px)"
    style:opacity={shown ? Math.max(0, 1 - dragY / 240) : 0}
    style:transition={dragging ? 'none' : `transform ${ms()}ms ease-out, opacity ${ms()}ms ease-out`}
    class="absolute inset-x-2 rounded-lg bg-pop shadow-pop"
  >
    {@render children(maxHeight)}
  </div>
</div>
