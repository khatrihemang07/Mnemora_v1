<!--
  Dialog: small modal with a title, body and an actions row. `overSheet` lifts it above a Sheet
  (z-50), for a Dialog opened from inside one: it then dims the whole Sheet, not only the page.
  `locked` keeps it open while work is under way: Escape, a click outside and Back do nothing.
  Opened by a key, focus returns on close to what the keyboard was on (or its row's neighbour when
  that is gone), unless `restoreFocus` says otherwise.
  When `quietOpen` answers true on opening, the Dialog itself takes focus instead of its first
  control, so no focus ring shows; Tab still reaches the controls.
-->
<script lang="ts">
  import { Dialog } from 'bits-ui';
  import type { Snippet } from 'svelte';
  import { closeOnBack } from '../router/back-button.svelte';
  import { viewport } from '../viewport.svelte';
  import { rememberOpener, trackFocusMemory } from './focus-memory';
  import { keyboardWasLastInput, trackPointerType } from './tooltip-gate';

  interface Props {
    open: boolean;
    title: string;
    description?: string;
    onclose: () => void;
    /** Content between the description and the actions: choices, a field. */
    children?: Snippet;
    actions: Snippet;
    overSheet?: boolean;
    locked?: boolean;
    /** Where focus goes on close, instead of back to what had it. For a Dialog whose opener is gone. */
    restoreFocus?: () => void;
    quietOpen?: () => boolean;
  }
  let {
    open,
    title,
    description,
    onclose,
    children,
    actions,
    overSheet = false,
    locked = false,
    restoreFocus,
    quietOpen,
  }: Props = $props();

  let content = $state<HTMLElement | null>(null);
  // Set per opening; `data-bare` keeps the Dialog's own box from drawing a ring.
  let quiet = $state(false);

  // Opened by a key (a menu item, say): focus returns to what the keyboard was on, or its neighbour.
  trackFocusMemory();
  trackPointerType();
  let opener: (() => HTMLElement | null) | null = null;

  closeOnBack(() => open, () => !locked && onclose());
</script>

<Dialog.Root {open} onOpenChange={(o) => !o && !locked && onclose()}>
  <Dialog.Portal>
    <Dialog.Overlay class="fixed inset-0 {overSheet ? 'z-60' : 'z-40'} bg-scrim" />
    <Dialog.Content
      bind:ref={content}
      data-bare={quiet ? '' : undefined}
      onOpenAutoFocus={(event) => {
        opener = !viewport.isPhone && keyboardWasLastInput() ? rememberOpener() : null;
        quiet = quietOpen?.() ?? false;
        if (!quiet) return;
        event.preventDefault();
        content?.focus({ preventScroll: true });
      }}
      escapeKeydownBehavior={locked ? 'ignore' : 'close'}
      interactOutsideBehavior={locked ? 'ignore' : 'close'}
      onCloseAutoFocus={(event) => {
        if (!restoreFocus) {
          const back = opener?.() ?? null;
          opener = null;
          if (!back) return;
          event.preventDefault();
          back.focus({ preventScroll: true });
          return;
        }
        event.preventDefault();
        restoreFocus();
      }}
      class="fixed top-1/2 left-1/2 {overSheet ? 'z-70' : 'z-50'} w-[min(92vw,26rem)] -translate-x-1/2 -translate-y-1/2 rounded-md bg-pop p-5 shadow-pop"
    >
      <Dialog.Title class="font-content text-base font-(weight:--display-weight) text-ink">{title}</Dialog.Title>
      {#if description}
        <Dialog.Description class="mt-1.5 font-content text-muted">{description}</Dialog.Description>
      {/if}
      {#if children}<div class="mt-4">{@render children()}</div>{/if}
      <div class="mt-5 flex flex-wrap justify-end gap-2">{@render actions()}</div>
    </Dialog.Content>
  </Dialog.Portal>
</Dialog.Root>
