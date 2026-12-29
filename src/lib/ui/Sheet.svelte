<!--
  Sheet: a bottom sheet (the phone "More" menu, pickers). Marked `data-editor-popup` so an open
  Entry editor does not close when the sheet is used. `restoreFocus` decides where focus goes on
  close; `returnFocus` sends it back to what had it when the sheet opened (on a desktop, when
  nothing else decides). `centered` makes it a panel in the middle of the window on desktop (still a bottom sheet on a phone); `bare` leaves the padding and the title row
  to the caller, who lays the whole sheet out (the title is then for screen readers only), and
  `autoFocus={false}` keeps focus on the sheet itself instead of its first field.

  On a phone the finger moves the sheet itself (sheet-scroller.ts, rules in sheet-drag.ts and
  sheet-motion.ts, ADR 0024): it slides up to `openHeight` (default `'fit'`: its content, at most 62% of
  the screen), follows the finger 1:1 up to full, and past full the same drag scrolls its content. A
  release settles on the nearest of closed, opening and full by speed; a pull below 45% of the opening
  height closes it, but only a pull that began at or below the opening height (a fling from full stops
  there). The scrim follows the progress. `cap` is a compact bar that sticks at the top once the sheet
  is full; `pinGrip` (bare sheets) keeps the grab handle pinned over the content as it scrolls, as tall as
  `--grip-h`; `footer` stays at the bottom, above the keyboard (`--kb`, from visualViewport), and slides
  down with the sheet when it closes. `pinFull` keeps the sheet full and not draggable (a host's
  full-screen view, which scrolls natively). The sheet keeps clear of the navigation bar, and toasts
  move to the top while it is open. `canClose` is asked before every close (spacer or scrim tap, a
  pull, Esc, Back, the Close button); false keeps the sheet open. A desktop sheet is a plain panel (a
  centred dialog or a bottom panel) with none of this.
-->
<script lang="ts">
  import { Dialog } from 'bits-ui';
  import { type Snippet, untrack } from 'svelte';
  import X from '~icons/lucide/x';
  import { keyboard } from '../keyboard.svelte';
  import { closeOnBack } from '../router/back-button.svelte';
  import { viewport } from '../viewport.svelte';
  import IconButton from './IconButton.svelte';
  import { prefersReducedMotion } from './reduced-motion';
  import { openSheets } from './sheet-open.svelte';
  import type { OpenHeight } from './sheet-motion';
  import { createSheetScroller, type SheetScroller } from './sheet-scroller';

  interface Props {
    open: boolean;
    title: string;
    onclose: () => void;
    restoreFocus?: () => void;
    /** Adds a Close button in the title row, for sheets with no other obvious way out. */
    closable?: boolean;
    /** Returns true when Esc belongs to something inside (a floating panel), so the sheet stays open. */
    guardEscape?: () => boolean;
    centered?: boolean;
    bare?: boolean;
    autoFocus?: boolean;
    /**
     * Phone only: how tall the sheet opens. `'fit'` (default) is its content, at most 62% of the
     * screen; a number is a fraction of the screen, at most the content; a function gets the visible
     * viewport and content heights in px. Never more than the content, never under 120px.
     */
    openHeight?: OpenHeight;
    /** Phone only: the sheet stays full and cannot be pulled (a host's full-screen view). */
    pinFull?: boolean;
    /** Phone only, with `bare`: the grab handle stays at the top while the content scrolls under it. */
    pinGrip?: boolean;
    /** Phone only: full is the whole screen even when the content is shorter (the Task sheet). */
    stretch?: boolean;
    /** Phone only: a compact bar that sticks at the top once the sheet is scrolled to full. */
    cap?: Snippet;
    /** Sticks to the bottom of the sheet, above the keyboard and the navigation bar. */
    footer?: Snippet;
    /** Asked before the sheet closes, by every way of closing; false keeps it open. */
    canClose?: () => boolean | Promise<boolean>;
    /** Desktop only, with `centered` and `bare`: a fixed panel (min(860px, 92vw) by min(760px, 88vh)) that never resizes to its content; the content lays itself out inside and scrolls its own parts. */
    fixedSize?: boolean;
    /** On a desktop, hand focus back to the element that had it when the sheet opened. */
    returnFocus?: boolean;
    children: Snippet;
  }
  let {
    open,
    title,
    onclose,
    restoreFocus,
    closable = false,
    guardEscape,
    centered = false,
    bare = false,
    autoFocus = true,
    openHeight = 'fit',
    pinFull = false,
    stretch = false,
    pinGrip = false,
    cap,
    footer,
    canClose,
    returnFocus = false,
    fixedSize = false,
    children,
  }: Props = $props();

  let panel = $state<HTMLElement | null>(null);
  let sheetEl = $state<HTMLElement | null>(null);
  let innerEl = $state<HTMLElement | null>(null);
  let footerH = $state(0);
  let scrimEl = $state<HTMLElement | null>(null);
  let capEl = $state<HTMLElement | null>(null);
  let scroller = $state.raw<SheetScroller | null>(null);
  // What had focus when the sheet opened (the button that opened it). A sheet is opened from outside
  // (there is no Trigger), so nothing else knows where focus should return to.
  let opener: Element | null = null;

  const phone = $derived(viewport.isPhone);
  // With the keyboard up the sheet pads its bottom by it (`--kb`), so its content and footer sit above it.
  const kb = $derived(phone && keyboard.open ? keyboard.inset : 0);

  let asking = false;
  /**
   * Every way of closing goes through here (spacer, scrim, pull, Esc, Back, the Close button), so a
   * host can say "not yet" (unsaved text). On a phone the sheet then slides out before `onclose`.
   */
  async function requestClose() {
    if (asking) return;
    asking = true;
    try {
      if (canClose && !(await canClose())) return scroller?.springBack();
      await scroller?.animateOut();
      onclose();
    } finally {
      asking = false;
    }
  }

  /** Closes by the same road as every other way out (`canClose` is asked), for a host's own key. */
  export const close = () => void requestClose();

  closeOnBack(() => open, () => void requestClose());

  // The toast host moves out of a sheet's way while one is open on a phone.
  $effect(() => {
    if (!open || !phone) return;
    untrack(() => (openSheets.count += 1));
    return () => {
      openSheets.count -= 1;
    };
  });

  // The phone's scroll engine lives as long as the sheet is open on a phone.
  $effect(() => {
    if (!open || !phone || !panel || !sheetEl || !innerEl || !scrimEl || !capEl) return;
    const parts = { ov: panel, panel: sheetEl, inner: innerEl, scrim: scrimEl, cap: capEl };
    const s = untrack(() =>
      createSheetScroller(parts, {
        openHeight: () => openHeight,
        kb: () => kb,
        reduceMotion: prefersReducedMotion,
        stretch: () => stretch,
        onrequestclose: () => void requestClose(),
      }),
    );
    scroller = s;
    return () => {
      s.destroy();
      scroller = null;
    };
  });
  $effect(() => {
    scroller?.pin(pinFull);
  });
  // The keyboard coming or going, or a new opening height, moves the marker.
  $effect(() => {
    void kb;
    void openHeight;
    scroller?.remeasure(true);
  });

  const clear = $derived(kb > 0 ? '0px' : 'env(safe-area-inset-bottom)');
  // The content ends above the footer (which sits outside the moving panel), or above the nav bar.
  const innerPadBottom = $derived(
    footer ? `${footerH + kb}px` : `calc(${bare ? clear : `0.75rem + ${clear}`} + ${kb}px)`,
  );
  const desktopPadBottom = $derived(bare ? 'env(safe-area-inset-bottom)' : 'calc(0.75rem + env(safe-area-inset-bottom))');
  const gripClass = 'h-1 w-9 rounded-full bg-[color-mix(in_oklch,var(--ink)_20%,transparent)]';
  const sidePad = 'pr-[calc(0.75rem+env(safe-area-inset-right))] pl-[calc(0.75rem+env(safe-area-inset-left))]';
</script>

{#snippet titleRow()}
  {#if bare}
    <Dialog.Title class="sr-only">{title}</Dialog.Title>
  {:else}
    <div class="flex items-center justify-between gap-2 pb-2">
      <Dialog.Title class="px-2 pt-1 text-xs font-medium text-muted">{title}</Dialog.Title>
      {#if closable}
        <IconButton icon={X} label="Close" class="phone:size-11" onclick={() => void requestClose()} />
      {/if}
    </div>
  {/if}
{/snippet}

<!-- Open is controlled both ways: bits never closes it by itself, so the content (and a Save / Discard question inside it) stays mounted until `canClose` agrees. -->
<Dialog.Root bind:open={() => open, (o) => !o && void requestClose()}>
  <Dialog.Portal>
    {#if !phone}
      <Dialog.Overlay data-editor-popup data-sheet-scrim class="fixed inset-0 z-40 {fixedSize ? 'bg-scrim/55' : 'bg-scrim'}" />
    {/if}
    <Dialog.Content
      bind:ref={panel}
      data-editor-popup
      data-bare={autoFocus ? undefined : ''}
      onEscapeKeydown={(e) => guardEscape?.() && e.preventDefault()}
      onInteractOutside={(e) => {
        // A toast's Undo is outside the sheet but never a reason to close it, and neither is a phone
        // menu (or the shield behind it, still there while it fades), nor a popover the sheet opens
        // over itself (a Task picker). The desktop scrim is not exempt: a click on it closes.
        if (
          e.target instanceof Element &&
          (e.target.closest('[data-sonner-toast], [data-phone-menu]') ||
            e.target.closest('[data-editor-popup]:not([data-sheet-scrim])'))
        )
          e.preventDefault();
      }}
      onOpenAutoFocus={(e) => {
        opener = document.activeElement;
        // On a phone nothing is focused on open: a ring on the first button helps no one.
        if (autoFocus && !phone) return;
        e.preventDefault();
        panel?.focus({ preventScroll: true });
      }}
      onCloseAutoFocus={(e) => {
        // On a phone focus is not handed back to the trigger: a touch user has no use for it, and
        // it would show a keyboard focus ring there. On a desktop it goes back to what opened the
        // sheet, if that is still on screen.
        if (!restoreFocus) {
          if (phone) e.preventDefault();
          else if (returnFocus && opener instanceof HTMLElement && opener !== document.body && opener.isConnected) {
            e.preventDefault();
            opener.focus();
          }
          opener = null;
          return;
        }
        e.preventDefault();
        restoreFocus();
      }}
      style={phone ? `--kb: ${kb}px;` : fixedSize ? undefined : `padding-bottom: ${desktopPadBottom};`}
      class={phone
        ? 'fixed inset-0 z-50 touch-pan-x touch-pan-y overflow-hidden overscroll-none outline-none'
        : `fixed inset-x-0 bottom-0 z-50 max-h-[90dvh] overflow-y-auto overscroll-contain rounded-t-lg bg-pop shadow-pop outline-none
          ${bare ? '' : `pt-3 ${sidePad}`}
          ${centered
            ? `desktop:inset-x-auto desktop:top-1/2 desktop:bottom-auto desktop:left-1/2 desktop:-translate-x-1/2 desktop:-translate-y-1/2 desktop:rounded-lg ${
                fixedSize
                  ? 'desktop:h-[min(760px,88vh)] desktop:max-h-none desktop:w-[min(860px,92vw)] desktop:overflow-hidden'
                  : 'desktop:max-h-[86dvh] desktop:w-[min(36rem,92vw)]'
              }`
            : ''}`}
    >
      {#if phone}
        <div bind:this={scrimEl} aria-hidden="true" class="pointer-events-none fixed inset-0 bg-scrim opacity-0"></div>
        <!-- A tap above the sheet closes it; Esc and Back are the keyboard's way. -->
        <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
        <div class="absolute inset-0" onclick={() => void requestClose()}></div>
        <!-- No `will-change` with `pinGrip`: on such a layer the compositor draws scrolled content a device pixel
             above the panel's top, over the pinned bar. The transform alone still composites the movement. -->
        <section
          bind:this={sheetEl}
          data-sheet-scroll
          class="absolute inset-x-0 bottom-0 overflow-hidden rounded-t-lg bg-pop shadow-[var(--elev-pop)]
            {pinGrip ? '' : 'will-change-transform'}"
        >
          <!-- With no `cap` the box is only the status-bar measure: never let it catch taps over the content. -->
          <div
            bind:this={capEl}
            inert
            class="pointer-events-none sticky top-0 z-[6] pt-[env(safe-area-inset-top)] opacity-0 transition-opacity duration-(--dur)
              {cap ? '' : 'pointer-events-none!'}"
          >
            {@render cap?.()}
          </div>
          <div bind:this={innerEl} style:--grip-h={pinGrip ? 'var(--sheet-grip-h)' : undefined} style:padding-bottom={innerPadBottom} style:height={pinFull ? '100%' : undefined} style:min-height={stretch ? '100%' : undefined} class="relative {bare ? '' : `pt-3 ${sidePad}`}">
            {#if bare}
              <div
                aria-hidden="true"
                class="pointer-events-none z-10 flex justify-center pt-2 {pinGrip
                  ? 'sticky top-0 -mb-(--grip-h) h-(--grip-h) bg-pop'
                  : 'absolute inset-x-0 top-0'}"
              >
                <span class={gripClass}></span>
              </div>
            {:else}
              <div aria-hidden="true" class="mx-auto -mt-2 mb-1.5 {gripClass}"></div>
            {/if}
            {@render titleRow()}
            {@render children()}
          </div>
        </section>
        {#if footer}
          <div
            bind:clientHeight={footerH}
            style:bottom="{kb}px"
            style:transform="translateY(var(--sheet-drop, 0px))"
            style:opacity="var(--sheet-fade, 1)"
            style:--clear={clear}
            class="absolute inset-x-0 z-[7] bg-pop pb-[var(--clear)]"
          >
            {@render footer()}
          </div>
        {/if}
      {:else}
        {#if bare}
          <div aria-hidden="true" class="pointer-events-none absolute inset-x-0 top-0 z-10 flex justify-center pt-2 desktop:hidden">
            <span class={gripClass}></span>
          </div>
        {:else}
          <div aria-hidden="true" class="mx-auto -mt-2 mb-1.5 desktop:hidden {gripClass}"></div>
        {/if}
        {@render titleRow()}
        {@render children()}
        {#if footer}
          <div class="sticky bottom-0 z-[4] bg-pop">{@render footer()}</div>
        {/if}
      {/if}
    </Dialog.Content>
  </Dialog.Portal>
</Dialog.Root>
