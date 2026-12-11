<!--
  Sheet: a bottom sheet (the phone "More" menu, pickers). Marked `data-editor-popup` so an open
  Entry editor does not close when the sheet is used. `restoreFocus` decides where focus goes on
  close; `returnFocus` sends it back to what had it when the sheet opened (on a desktop, when
  nothing else decides). `centered` makes it a panel in the middle of the window on desktop (still a bottom sheet on a phone); `bare` leaves the padding and the title row
  to the caller, who lays the whole sheet out (the title is then for screen readers only), and
  `autoFocus={false}` keeps focus on the sheet itself instead of its first field. On a phone every
  sheet can be pulled down to close (see sheet-swipe.ts), rises above the on-screen keyboard, and
  keeps clear of the navigation bar at the bottom; `tall` makes it nearly full height. `snap` (phone
  only) gives it two heights: it always opens at part (62% of the screen), a pull up opens it fully
  (below the status bar), a pull down from full goes back to part, a pull down from part closes. `expanded`
  (bindable) says whether it is full, and a host sets it to force full; with the keyboard up, full ends at the
  keyboard. `canClose` is asked before every close (scrim, Esc, Back, a pull); false keeps the sheet open.
-->
<script lang="ts">
  import { Dialog } from 'bits-ui';
  import { type Snippet, untrack } from 'svelte';
  import X from '~icons/lucide/x';
  import { keyboard } from '../keyboard.svelte';
  import { SNAP_PART_FRACTION } from '../swipe';
  import { closeOnBack } from '../router/back-button.svelte';
  import { viewport } from '../viewport.svelte';
  import IconButton from './IconButton.svelte';
  import { prefersReducedMotion } from './reduced-motion';
  import { openSheets } from './sheet-open.svelte';
  import { sheetSwipe } from './sheet-swipe';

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
    /** Nearly full height on a phone, for a sheet that is a page of its own. */
    tall?: boolean;
    /** Phone only: two heights, part and full (see above). A desktop sheet is unchanged. */
    snap?: boolean;
    /** With `snap`: the sheet is at its full height. Bindable; set it to open the sheet fully. */
    expanded?: boolean;
    /** With `snap`: the sheet stays at full and cannot be pulled (a host's full-screen view). */
    lockFull?: boolean;
    /** Asked before the sheet closes; false keeps it open. */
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
    tall = false,
    snap = false,
    expanded = $bindable(false),
    lockFull = false,
    canClose,
    returnFocus = false,
    children,
  }: Props = $props();

  let panel = $state<HTMLElement | null>(null);
  // What had focus when the sheet opened (the button that opened it). A sheet is opened from outside
  // (there is no Trigger), so nothing else knows where focus should return to.
  let opener: Element | null = null;

  // Android Back closes the sheet instead of leaving the screen.
  let asking = false;
  /** Every way of closing goes through here, so a host can say "not yet" (unsaved text). */
  function requestClose() {
    if (!canClose) return onclose();
    if (asking) return;
    asking = true;
    void (async () => {
      try {
        if (await canClose()) onclose();
      } finally {
        asking = false;
      }
    })();
  }

  closeOnBack(() => open, requestClose);

  // The toast host moves out of a sheet's way while one is open on a phone.
  $effect(() => {
    if (!open || !viewport.isPhone) return;
    untrack(() => (openSheets.count += 1));
    return () => {
      openSheets.count -= 1;
    };
  });

  // Pull down to close, on a phone only (a centred panel on a desktop has nothing to pull).
  $effect(() => {
    if (!open || !viewport.isPhone || !panel) return;
    return sheetSwipe(panel, {
      mayClose: canClose,
      onclose,
      reduceMotion: prefersReducedMotion,
      snap: snapOn
        ? {
            state: () => (expanded ? 'full' : 'part'),
            set: (to) => (expanded = to === 'full'),
            lift: () => lift,
            locked: () => lockFull,
          }
        : undefined,
    });
  });

  // Back at part height the sheet shows its top again: what was scrolled at full would hide the title.
  $effect(() => {
    if (snapOn && !expanded && panel) panel.scrollTop = 0;
  });

  // With the keyboard up the sheet rides on it, flush against it (no bottom padding or safe-area);
  // otherwise it keeps clear of the navigation bar.
  const snapOn = $derived(snap && viewport.isPhone);
  const lift = $derived(viewport.isPhone && keyboard.open ? keyboard.inset : 0);
  const clear = $derived(lift > 0 ? '0px' : 'env(safe-area-inset-bottom)');
  // A snapping sheet: part is 62dvh, full is the screen below the status bar (down to the keyboard).
  const fullHeight = $derived(`calc(100dvh - env(safe-area-inset-top) - ${lift}px)`);
  const snapStyle = $derived(
    snapOn
      ? ` height: ${expanded ? fullHeight : `min(${SNAP_PART_FRACTION * 100}dvh, ${fullHeight})`}; max-height: ${fullHeight};`
      : '',
  );
  const sheetStyle = $derived(
    `padding-bottom: ${bare || lift > 0 ? clear : `calc(0.75rem + ${clear})`};` +
      (lift > 0 ? ` bottom: ${lift}px; max-height: calc(90dvh - ${lift}px);` : '') +
      snapStyle,
  );
</script>

<!-- Open is controlled both ways: bits never closes it by itself, so the content (and a Save / Discard question inside it) stays mounted until `canClose` agrees. -->
<Dialog.Root bind:open={() => open, (o) => !o && requestClose()}>
  <Dialog.Portal>
    <Dialog.Overlay data-editor-popup class="fixed inset-0 z-40 bg-scrim" />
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
        if (autoFocus && !viewport.isPhone) return;
        e.preventDefault();
        panel?.focus();
      }}
      onCloseAutoFocus={(e) => {
        // On a phone focus is not handed back to the trigger: a touch user has no use for it, and
        // it would show a keyboard focus ring there. On a desktop it goes back to what opened the
        // sheet, if that is still on screen.
        if (!restoreFocus) {
          if (viewport.isPhone) e.preventDefault();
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
      style={sheetStyle}
      class="fixed inset-x-0 bottom-0 z-50 max-h-[90dvh] overflow-y-auto overscroll-contain rounded-t-lg bg-pop shadow-pop outline-none
        {snapOn ? 'transition-[height] duration-(--dur) ease-out' : ''}
        {tall ? 'phone:h-[88dvh] phone:max-h-[88dvh]' : ''}
        {bare
        ? ''
        : 'pt-3 pr-[calc(0.75rem+env(safe-area-inset-right))] pl-[calc(0.75rem+env(safe-area-inset-left))]'}
        {centered
        ? 'desktop:inset-x-auto desktop:top-1/2 desktop:bottom-auto desktop:left-1/2 desktop:max-h-[86dvh] desktop:w-[min(36rem,92vw)] desktop:-translate-x-1/2 desktop:-translate-y-1/2 desktop:rounded-lg'
        : ''}"
    >
      {#if bare}
        <div aria-hidden="true" class="pointer-events-none absolute inset-x-0 top-0 z-10 flex justify-center pt-2 desktop:hidden">
          <span class="h-1 w-9 rounded-full bg-[color-mix(in_oklch,var(--ink)_20%,transparent)]"></span>
        </div>
        <Dialog.Title class="sr-only">{title}</Dialog.Title>
      {:else}
        <div aria-hidden="true" class="mx-auto -mt-2 mb-1.5 h-1 w-9 rounded-full bg-[color-mix(in_oklch,var(--ink)_20%,transparent)] desktop:hidden"></div>
        <div class="flex items-center justify-between gap-2 pb-2">
          <Dialog.Title class="px-2 pt-1 text-xs font-medium text-muted">{title}</Dialog.Title>
          {#if closable}
            <IconButton icon={X} label="Close" class="phone:size-11" onclick={requestClose} />
          {/if}
        </div>
      {/if}
      {@render children()}
    </Dialog.Content>
  </Dialog.Portal>
</Dialog.Root>
