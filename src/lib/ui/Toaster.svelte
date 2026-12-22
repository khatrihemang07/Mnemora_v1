<!--
  Toaster: the single toast host (N5-A). Bottom-left on desktop, one toast at a time (a new one replaces it, same-kind Undo toasts merge: see toast.ts), up to two lines with an ellipsis, pauses on hover.
  Lifetimes come from toast.ts: 5s with a button or an error, 2s for a plain confirmation.
  On desktop it is one compact line, as in the reference: the text (a List name or date in it can be underlined, `ToastText`), the action as a semibold accent text button, then a 16px × to close it. Every toast, the phone's too, is sized to its text on the inverse surface (`--inverse-bg`), with no border, radius 8, 52px tall.
  A new toast replaces the one on show, which slides up and fades (toast.ts).
  On the phone it sits above the tab bar (above a page's bottom bar, the + button or the AI composer too, when one is shown), and moves to the top of the screen while a bottom sheet is
  open: the sheet covers the bottom, and a toast there would sit on its content (a picker's summary
  line, a comment box). The top is the scrim, which the toast and its Undo can use freely.
  On the phone a toast swipes away sideways or towards its own edge (down at the bottom, up at the top); a tap on it neither pauses nor extends it. A swipe ends the Undo group as a timeout does (toast.ts).
-->
<script lang="ts">
  import { Toaster } from 'svelte-sonner';
  import { keyboard } from '../keyboard.svelte';
  import { viewport } from '../viewport.svelte';
  import { openSheets, phoneBottom, phoneFab, phoneViewBar } from './sheet-open.svelte';
  import { MINOR_MS, toastSwipeDirections } from './toast';

  /** A page's bottom bar (Todo's View bar, the Reflections kind bar), in pixels (`h-14`), between the tab bar and the + button. */
  const VIEW_BAR = 56;
  /** The phone tab bar's height, which `phoneBottom` counts and the keyboard covers. */
  const TAB_BAR = 72;
  /**
   * Turns off sonner's focus-the-toasts hotkey (default ⌥T, which is the Todo Module key). Not `[]`:
   * sonner tests `hotkey.every(...)`, which is true for an empty list, so every key would focus it.
   */
  const NO_HOTKEY = ['mnemora-no-hotkey'];

  const atTop = $derived(viewport.isPhone && openSheets.count > 0);
  /** How far up from the bottom a phone's toasts sit: above a page's own bottom when it has one. */
  const lift = $derived(
    keyboard.open
      ? // The keyboard covers the tab bar: sit just above it (and above a page's own dock, which rides on it).
        keyboard.inset + Math.max(phoneBottom.px - TAB_BAR, 0) + 12
      : phoneBottom.px > 0
        ? phoneBottom.px
        : 72 + (phoneViewBar.shown ? VIEW_BAR : 0) + (phoneFab.shown ? 72 : 0),
  );

  // A tap on a phone is followed by emulated mouse events, and sonner pauses a toast for as long as
  // it thinks a mouse hovers it: that would hold the toast up for good. Swallow them before sonner
  // sees them. (Touch pointer events still reach it, so a swipe works; a tap only pauses for its
  // own length and the toast keeps the time it had left.)
  $effect(() => {
    if (!viewport.isPhone) return;
    const swallow = (e: Event) => {
      if (e.target instanceof Element && e.target.closest('[data-sonner-toaster]')) e.stopPropagation();
    };
    const types = ['mouseenter', 'mousemove', 'mouseleave'] as const;
    for (const t of types) document.addEventListener(t, swallow, true);

    // Sonner pauses on pointerdown and resumes only on pointerup. A touch that ends in
    // pointercancel (edge-back, notification shade) or a hidden app would leave the toast paused
    // for good, so finish the press for it with a pointerup of our own.
    const release = (on: Element | null) =>
      (on?.closest('[data-sonner-toaster]') ? on : document.querySelector('[data-sonner-toaster]'))?.dispatchEvent(
        new PointerEvent('pointerup', { bubbles: true }),
      );
    const cancelled = (e: Event) => e.target instanceof Element && e.target.closest('[data-sonner-toaster]') && release(e.target);
    const away = () => release(null);
    const hidden = () => document.visibilityState === 'hidden' && away();
    document.addEventListener('pointercancel', cancelled, true);
    document.addEventListener('visibilitychange', hidden);
    window.addEventListener('blur', away);
    return () => {
      for (const t of types) document.removeEventListener(t, swallow, true);
      document.removeEventListener('pointercancel', cancelled, true);
      document.removeEventListener('visibilitychange', hidden);
      window.removeEventListener('blur', away);
    };
  });
</script>

<Toaster
  position={atTop ? 'top-center' : viewport.isPhone ? 'bottom-right' : 'bottom-left'}
  visibleToasts={1}
  closeButton={!viewport.isPhone}
  hotkey={NO_HOTKEY}
  swipeDirections={toastSwipeDirections(viewport.isPhone, atTop)}
  duration={MINOR_MS}
  offset={16}
  mobileOffset={{
    top: 'calc(8px + env(safe-area-inset-top))',
    bottom: viewport.isPhone ? `calc(${lift}px + env(safe-area-inset-bottom))` : 16,
    left: 'calc(16px + env(safe-area-inset-left))',
    right: 'calc(16px + env(safe-area-inset-right))',
  }}
  toastOptions={{ class: 'mnemora-toast' }}
/>

<style>
  /* `html` outranks svelte-sonner's own [data-sonner-theme] colours, which ignore our theme. */
  :global(html [data-sonner-toaster][data-sonner-theme]) {
    --normal-bg: var(--inverse-bg);
    --normal-text: var(--inverse-ink);
    --normal-border: transparent;
    --border-radius: var(--r1);
    --success-bg: var(--inverse-bg);
    --success-text: var(--inverse-ink);
    --success-border: transparent;
    --error-bg: var(--inverse-bg);
    --error-text: var(--inverse-danger);
    --error-border: transparent;
    font-family: var(--f-ui);
  }
  /* A modal (the Task sheet) turns pointer events off on the page; a toast with Undo must stay clickable. */
  :global(html [data-sonner-toast]) {
    pointer-events: auto;
  }
  /* The look, everywhere: sized to its text, a flat lighter surface with no border, 52px tall (20px line, 16px above and below). */
  :global(html [data-sonner-toast][data-styled='true']) {
    width: max-content;
    max-width: 100%;
    padding: 16px 12px 16px 16px;
    align-items: center;
    gap: 12px;
    font-size: 13px;
    line-height: 20px;
    border: none;
    box-shadow: var(--elev-pop);
  }
  /* Under 600px sonner stretches the toaster from the left margin; keep a long toast on screen. */
  @media (max-width: 600px) {
    :global(html [data-sonner-toaster] [data-sonner-toast][data-styled='true']) {
      max-width: calc(100% - var(--mobile-offset-left) * 2);
    }
  }
  /* At most two lines, then an ellipsis; the content column already shrinks (min-width 0), so the button stays visible. */
  :global(html [data-sonner-toast] [data-title]) {
    display: -webkit-box;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    overflow: hidden;
    font-weight: 400;
  }
  /* The action (Open, Undo, Redo...) is a semibold accent text button. */
  :global(html [data-sonner-toast][data-styled='true'] [data-button]) {
    background: transparent;
    color: var(--inverse-accent);
    font-weight: 600;
    font-size: 13px;
    height: auto;
    margin: 0;
    padding: 0 4px;
    transition: background var(--dur) ease-out;
  }
  :global(html [data-sonner-toast][data-styled='true'] [data-button]:hover) {
    background: var(--inverse-hover);
  }
  /* On a phone a toast's button is a 44px touch target. */
  :global(html[data-phone] [data-sonner-toast][data-styled='true'] [data-button]) {
    min-height: 44px;
    min-width: 44px;
    padding-inline: 12px;
  }
  /* Desktop: one line, and the 16px × sits at the end, inline. */
  :global(html:not([data-phone]) [data-sonner-toast][data-styled='true'] [data-title]) {
    display: block;
    white-space: nowrap;
    text-overflow: ellipsis;
    line-clamp: 1;
  }
  :global(html:not([data-phone]) [data-sonner-toast][data-styled='true'] [data-close-button]) {
    position: static;
    order: 99;
    flex-shrink: 0;
    transform: none;
    width: 16px;
    height: 16px;
    padding: 0;
    border: none;
    border-radius: var(--r1);
    background: transparent;
    color: var(--inverse-muted);
  }
  :global(html:not([data-phone]) [data-sonner-toast][data-styled='true'] [data-close-button] svg) {
    width: 16px;
    height: 16px;
  }
  /* Sonner's 356px, plus what the wider gaps below take, so they cost a message no letters. */
  :global(html:not([data-phone]) [data-sonner-toaster][data-sonner-theme]) {
    width: 388px;
  }
  /* Sonner's cross fills half its box; the reference's fills most of it. */
  :global(html:not([data-phone]) [data-sonner-toast][data-styled='true'] [data-close-button] svg line) {
    transform: scale(1.5);
    transform-origin: center;
  }
  /* The reference's spacing: the words, the action and the × stand well apart. */
  :global(html:not([data-phone]) [data-sonner-toast][data-styled='true']) {
    gap: 20px;
    padding-right: 20px;
  }
  :global(html:not([data-phone]) [data-sonner-toast][data-styled='true'] [data-button]) {
    padding: 0 8px;
  }
  :global(html:not([data-phone]) [data-sonner-toast][data-styled='true'] [data-close-button]:hover) {
    background: var(--inverse-hover);
    color: var(--inverse-ink);
  }
  /* A List name in the words is a link: it keeps the text's colour. */
  :global(html [data-sonner-toast] [data-title] button) {
    color: inherit;
    font: inherit;
  }
  /*
   * A toast replaced by a newer one (toast.ts dismisses it) slides up and fades together with its
   * content, in --dur-toast (instant under Reduce motion). Sonner unmounts it at 200ms.
   * `[data-expanded]` is there to outrank sonner's own rule, which slides it down (translateY(40%)).
   */
  :global(html [data-sonner-toast][data-removed='true'][data-front='false'][data-swipe-out='false'][data-expanded]) {
    --y: translateY(-40%);
    opacity: 0;
    transition:
      transform var(--dur-toast) ease-out,
      opacity var(--dur-toast) ease-out;
  }
  :global(html [data-sonner-toast][data-removed='true'][data-front='false'][data-styled='true'] > *) {
    opacity: 1;
  }
</style>
