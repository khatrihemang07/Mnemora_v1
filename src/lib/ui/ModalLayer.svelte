<!--
  ModalLayer: puts its content in a layer of its own that stays usable above an open Sheet or Dialog.
  A modal Sheet locks the page behind it (no pointer events, focus held inside), and anything shown
  outside it, such as the phone's Quick add card, is dead until the Sheet closes. Content inside a
  layer like this one is part of the lock's stack, so it takes the pointer and the focus, and Esc
  (`onescape`) closes only this layer. It draws nothing itself: the content brings its own scrim.
-->
<script lang="ts">
  import { Dialog } from 'bits-ui';
  import type { Snippet } from 'svelte';

  interface Props {
    /** Screen-reader name of the layer. */
    label: string;
    /** Esc (when focus is not in something that handles it) or any other way of asking to close. */
    onescape: () => void;
    children: Snippet;
  }
  let { label, onescape, children }: Props = $props();
</script>

<Dialog.Root open onOpenChange={(o) => !o && onescape()}>
  <Dialog.Portal>
    <Dialog.Content
      aria-describedby={undefined}
      interactOutsideBehavior="ignore"
      onOpenAutoFocus={(e) => e.preventDefault()}
      onCloseAutoFocus={(e) => e.preventDefault()}
      class="fixed inset-0 z-55 outline-none"
    >
      <Dialog.Title class="sr-only">{label}</Dialog.Title>
      {@render children()}
    </Dialog.Content>
  </Dialog.Portal>
</Dialog.Root>
