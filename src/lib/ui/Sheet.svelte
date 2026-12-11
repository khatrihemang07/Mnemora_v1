<!--
  Sheet: a bottom sheet (the phone "More" menu, pickers). Marked `data-editor-popup` so an open
  Entry editor does not close when the sheet is used. `restoreFocus` decides where focus goes on
  close; `returnFocus` sends it back to what had it when the sheet opened (on a desktop, when
  nothing else decides). `centered` makes it a panel in the middle of the window on desktop (still a bottom sheet on a phone); `bare` leaves the padding and the title row
  to the caller, who lays the whole sheet out (the title is then for screen readers only), and
  `autoFocus={false}` keeps focus on the sheet itself instead of its first field.

  On a phone the sheet is one native scroll container (the engine of docs/design/task-sheet-prototype.html,
  in sheet-scroller.ts, with its rules in sheet-motion.ts): a transparent spacer you can tap to close,
  an opening marker, then the sheet. It opens by scrolling to `openHeight` (default `'fit'`: its
  content, at most 62% of the screen), rests only there or at full, and never rises past its content.
  A pull below 45% of the opening height closes it, but only a pull that began at or above the opening
  height (a fling from full stops there). The scrim follows the progress. `cap` is a compact bar that
  sticks at the top once the sheet is scrolled to full; `footer` sticks to the bottom, above the
  keyboard (`--kb`, from visualViewport). `pinFull` keeps the sheet full and not pullable (a host's
  full-screen view). The sheet keeps clear of the navigation bar, and toasts move to the top while it
  is open. `canClose` is asked before every close (spacer or scrim tap, a pull, Esc, Back, the Close
  button); false keeps the sheet open. A desktop sheet is a plain panel (a centred dialog or a
  bottom panel) with none of this.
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
    /** Phone only: a compact bar that sticks at the top once the sheet is scrolled to full. */
    cap?: Snippet;
    /** Sticks to the bottom of the sheet, above the keyboard and the navigation bar. */
    footer?: Snippet;
    /** Asked before the sheet closes, by every way of closing; false keeps it open. */
    canClose?: () => boolean | Promise<boolean>;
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
    cap,
    footer,
    canClose,
    returnFocus = false,
    children,
  }: Props = $props();

  let panel = $state<HTMLElement | null>(null);
  let spacerEl = $state<HTMLElement | null>(null);
  let markerEl = $state<HTMLElement | null>(null);
  let sheetEl = $state<HTMLElement | null>(null);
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
    if (!open || !phone || !panel || !spacerEl || !markerEl || !sheetEl || !scrimEl || !capEl) return;
    const parts = { ov: panel, spacer: spacerEl, marker: markerEl, sheet: sheetEl, scrim: scrimEl, cap: capEl };
    const s = untrack(() =>
      createSheetScroller(parts, {
        openHeight: () => openHeight,
        kb: () => kb,
        reduceMotion: prefersReducedMotion,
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
  // Pinned: the sheet starts where the cap strip ends (`--cap-h`, measured by the engine, at least the
  // status bar), the same top a sheet scrolled to full has.
  const sheetMarginTop = $derived(pinFull ? 'var(--cap-h, env(safe-area-inset-top))' : undefined);
  const sheetHeight = $derived(pinFull ? `calc(100% - var(--cap-h, env(safe-area-inset-top)) - ${kb}px)` : undefined);
  const sheetPadBottom = $derived(
    pinFull
      ? footer ? '0px' : clear
      : `calc(${footer ? '0px' : bare ? clear : `calc(0.75rem + ${clear})`} + ${kb}px)`,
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
      <Dialog.Overlay data-editor-popup class="fixed inset-0 z-40 bg-scrim" />
    {/if}
    <Dialog.Content
      bind:ref={panel}
      data-editor-popup
      data-bare={autoFocus ? undefined : ''}
      onEscapeKeydown={(e) => guardEscape?.() && e.preventDefault()}
      onInteractOutside={(e) => {
        // A toast's Undo is outside the sheet but never a reason to close it.
        if (e.target instanceof Element && e.target.closest('[data-sonner-toast]')) e.preventDefault();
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
      style={phone ? `--kb: ${kb}px;` : `padding-bottom: ${desktopPadBottom};`}
      class={phone
        ? 'fixed inset-0 z-50 overflow-y-auto overscroll-contain outline-none [overflow-anchor:none] [scroll-snap-type:y_mandatory] data-pinned:[scroll-snap-type:none] [scrollbar-width:none] [&::-webkit-scrollbar]:hidden'
        : `fixed inset-x-0 bottom-0 z-50 max-h-[90dvh] overflow-y-auto overscroll-contain rounded-t-lg bg-pop shadow-pop outline-none
          ${bare ? '' : `pt-3 ${sidePad}`}
          ${centered
            ? 'desktop:inset-x-auto desktop:top-1/2 desktop:bottom-auto desktop:left-1/2 desktop:max-h-[86dvh] desktop:w-[min(36rem,92vw)] desktop:-translate-x-1/2 desktop:-translate-y-1/2 desktop:rounded-lg'
            : ''}`}
    >
      {#if phone}
        <div bind:this={scrimEl} aria-hidden="true" class="pointer-events-none fixed inset-0 bg-scrim opacity-0"></div>
        <!-- A tap above the sheet closes it; Esc and Back are the keyboard's way. -->
        <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
        <div bind:this={spacerEl} class="h-full [scroll-snap-align:start]" onclick={() => void requestClose()}></div>
        <div
          bind:this={markerEl}
          aria-hidden="true"
          class="pointer-events-none absolute top-0 left-0 size-px [scroll-snap-align:start] [scroll-snap-stop:always]"
        ></div>
        <section
          bind:this={sheetEl}
          style:margin-top={sheetMarginTop}
          style:height={sheetHeight}
          style:overflow-y={pinFull ? 'auto' : undefined}
          style:padding-bottom={sheetPadBottom}
          class="relative rounded-t-lg bg-pop shadow-[var(--elev-pop),0_100vh_0_0_var(--pop)] [scroll-snap-align:start]
            {bare ? '' : `pt-3 ${sidePad}`}"
        >
          <div
            bind:this={capEl}
            inert
            class="pointer-events-none sticky top-0 z-[6] rounded-t-lg bg-pop pt-[env(safe-area-inset-top)] opacity-0 transition-opacity duration-(--dur)"
          >
            {@render cap?.()}
          </div>
          {#if bare}
            <div aria-hidden="true" class="pointer-events-none absolute inset-x-0 top-0 z-10 flex justify-center pt-2">
              <span class={gripClass}></span>
            </div>
          {:else}
            <div aria-hidden="true" class="mx-auto -mt-2 mb-1.5 {gripClass}"></div>
          {/if}
          {@render titleRow()}
          {@render children()}
          {#if footer}
            <div class="sticky z-[4] bg-pop pb-[var(--clear)]" style:bottom="{kb}px" style:--clear={clear}>
              {@render footer()}
            </div>
          {/if}
        </section>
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
