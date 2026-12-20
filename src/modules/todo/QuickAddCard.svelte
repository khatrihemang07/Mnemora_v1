<!--
  QuickAddCard: the phone's Quick add, a compact card docked just above the on-screen keyboard
  (not a Sheet: it never drags, has a small handle and no full-height state). A scrim dims the list; a
  tap on it, Android Back or a swipe down on the card closes it, each asking first through `canClose`
  when there is a draft. Putting the keyboard away keeps the card: it goes to the bottom of the screen
  with its draft, so the first Back hides the keyboard (Android takes it) and the second closes. After
  an add that the page behind does not show, the host calls `announce`: the card lifts 64px (FastOutSlowIn, 300 ms) and a 48px bar under it
  fades and scales in with "Added to “Inbox”" and Show; the first keystroke fades the bar out (100 ms)
  and the card drops back 150 ms later (BAR in quick-add-card.ts). A second add only changes the text.
  The card is there at once, opaque, and moves only with the keyboard (it fades out on close).
  A handle sits 11px from its top. `children` gets the tallest the title field may grow, 40% of the screen above the keyboard
  (quick-add-card.ts), so the card never covers the status bar and the buttons stay visible.
-->
<script lang="ts">
  import { type Snippet, untrack } from 'svelte';
  import { keyboard } from '../../lib/keyboard.svelte';
  import ActionBar from '../../lib/ui/ActionBar.svelte';
  import { closeOnBack } from '../../lib/router/back-button.svelte';
  import { prefersReducedMotion } from '../../lib/ui/reduced-motion';
  import { createVelocity } from '../../lib/ui/sheet-drag';
  import { openSheets } from '../../lib/ui/sheet-open.svelte';
  import { BAR, cardDropDelayMs, cardMaxHeight, cardPosition, createAddedBar, SETTLE_MS, swipeCloses } from './quick-add-card';

  interface Props {
    onclose: () => void;
    /** Asked before every close; false keeps the card open (a draft, answered "Keep editing"). */
    canClose: () => boolean | Promise<boolean>;
    /** A picker or question that takes the keyboard is up: the card then holds its place. */
    pickerOpen: () => boolean;
    children: Snippet<[number]>;
  }
  let { onclose, canClose, pickerOpen, children }: Props = $props();

  // While a picker (or the draft question) has the keyboard away the card stays where the keyboard
  // was, so it is not stranded low. Put away by hand, it goes to the bottom of the screen.
  let heldHeight = $state(0);
  $effect(() => {
    const height = keyboard.height;
    if (!keyboard.open) return;
    const timer = setTimeout(() => (heldHeight = height), SETTLE_MS);
    return () => clearTimeout(timer);
  });
  let pickerSinceKeyboard = false;
  $effect(() => {
    const keyboardOpen = keyboard.open;
    const pickerUp = pickerOpen();
    if (pickerUp) pickerSinceKeyboard = true;
    else if (keyboardOpen) pickerSinceKeyboard = false;
    const delay = cardDropDelayMs({ keyboardOpen, pickerUp, pickerSinceKeyboard });
    if (delay === null) return;
    const timer = setTimeout(() => (heldHeight = 0), delay);
    return () => clearTimeout(timer);
  });
  const maxHeight = $derived(
    cardMaxHeight(typeof window === 'undefined' ? 800 : window.innerHeight, keyboard.open ? keyboard.height : heldHeight),
  );
  const position = $derived(cardPosition({ keyboardOpen: keyboard.open, inset: keyboard.inset, heldHeight }));
  const ms = () => (prefersReducedMotion() ? 0 : 220);

  // Shown at once: the card is opaque from its first frame and only fades out on close.
  let shown = $state(true);
  // The dim fades in (it is not the card, which is there at once).
  let scrimShown = $state(false);
  $effect(() => {
    const frame = requestAnimationFrame(() => (scrimShown = true));
    return () => cancelAnimationFrame(frame);
  });
  let dragY = $state(0);
  let dragging = $state(false);
  let asking = false;

  // The toast host moves out of the way while the card is up.
  $effect(() => {
    untrack(() => (openSheets.count += 1));
    return () => {
      openSheets.count -= 1;
    };
  });

  /** True once the card has closed. */
  async function requestClose(): Promise<boolean> {
    if (asking) return false;
    asking = true;
    // A swiped card goes back to its place first, so a draft question never leaves it hanging low.
    dragY = 0;
    try {
      if (!(await canClose())) return false;
      shown = false;
      addedBar.shut();
      await new Promise((r) => setTimeout(r, ms()));
      onclose();
      return true;
    } finally {
      asking = false;
    }
  }

  /** Closes the card as Esc or Back would, asking first about a draft; true once closed. */
  export const close = (): Promise<boolean> => requestClose();

  closeOnBack(() => true, () => void requestClose());

  interface Added {
    message: string;
    onshow: () => void;
  }
  const addedBar = createAddedBar();
  // Kept while the bar leaves, so its text does not blank as it fades.
  let added = $state.raw<Added | null>(null);
  let lifted = $state(false);
  let barIn = $state(false);
  let dropTimer: ReturnType<typeof setTimeout> | undefined;
  $effect(() => () => clearTimeout(dropTimer));

  /** Lifts the card for the bar under it: what just happened, with Show (which closes the card first). */
  export function announce(message: string, onshow: () => void) {
    const step = addedBar.added();
    // A reply that arrives while the card closes must not lift it.
    if (step === 'none') return;
    added = { message, onshow };
    if (step === 'update') return;
    clearTimeout(dropTimer);
    lifted = true;
    barIn = true;
  }
  /** The first keystroke: the bar fades out, the card drops back a beat later. */
  function typed() {
    if (addedBar.typed() !== 'leave') return;
    barIn = false;
    clearTimeout(dropTimer);
    dropTimer = setTimeout(() => {
      lifted = false;
      addedBar.dropped();
    }, prefersReducedMotion() ? 0 : BAR.dropAfterKeyMs);
  }
  async function show(then: () => void) {
    if (await requestClose()) then();
  }
  const easing = 'cubic-bezier(0.4, 0, 0.2, 1)';

  // A touch on the card's own padding must not take focus from the title: the keyboard would go.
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

<div data-editor-popup class="fixed inset-0 z-55 pointer-events-auto">
  <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
  <div
    class="absolute inset-0 bg-scrim transition-opacity ease-out {shown && scrimShown ? 'opacity-100' : 'opacity-0'}"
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
    oninput={typed}
    {ontouchstart}
    ontouchend={ontouchend}
    ontouchcancel={ontouchend}
    style:bottom={position.bottom}
    style:transform="translateY({(shown ? dragY : 0) - (lifted ? BAR.liftPx : 0)}px)"
    style:opacity={shown ? Math.max(0, 1 - dragY / 240) : 0}
    style:transition={dragging
      ? 'none'
      : `transform ${prefersReducedMotion() ? 0 : BAR.liftMs}ms ${easing}, opacity ${ms()}ms ease-out${position.slides ? `, bottom ${ms()}ms ease-out` : ''}`}
    class="absolute inset-x-2"
  >
    <div class="relative rounded-card bg-pop shadow-pop">
      <span aria-hidden="true" class="pointer-events-none absolute top-[11px] left-1/2 h-1 w-6 -translate-x-1/2 rounded-full bg-ink/20"></span>
      {@render children(maxHeight)}
    </div>
    <!-- Always mounted, so even the first bar fades in. Under the card: lifted with it, it ends where the card's bottom was, above the keyboard. -->
    <div
      class="absolute inset-x-0 top-full mt-4 {barIn ? '' : 'pointer-events-none'}"
      style:opacity={barIn ? 1 : 0}
      style:transform="scale({barIn ? 1 : BAR.scaleFrom})"
      style:transition={prefersReducedMotion()
        ? 'none'
        : barIn
          ? `opacity ${BAR.liftMs}ms ${easing}, transform ${BAR.liftMs}ms ${easing}`
          : `opacity ${BAR.fadeOutMs}ms linear`}
    >
      {#if added}
        <ActionBar message={added.message} action="Show" onaction={() => added && void show(added.onshow)} />
      {/if}
    </div>
  </div>
</div>
