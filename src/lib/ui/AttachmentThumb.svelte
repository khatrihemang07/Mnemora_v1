<!--
  AttachmentThumb: an image Attachment as a rounded square (like a photo in a chat), the picture
  cropped to fill it. `arrived` false is a file still on its way from another device: the thumbnail
  (or a blank tile when even that has not come) wears a small cloud badge. Tapping or clicking is
  `onclick`; `onremove` adds a small round ✕ at the corner (an Attachment being edited out).
  `src` is the thumbnail's URL; a pending file that is still importing shows its own preview.
-->
<script lang="ts">
  import Cloud from '~icons/lucide/cloud';
  import Image from '~icons/lucide/image';
  import X from '~icons/lucide/x';
  import type { HTMLButtonAttributes } from 'svelte/elements';

  interface Props extends Omit<HTMLButtonAttributes, 'children'> {
    src: string | null;
    /** The file's name: its accessible name. */
    name: string;
    arrived?: boolean;
    onremove?: () => void;
    class?: string;
  }
  let { src, name, arrived = true, onremove, class: cls = '', ...rest }: Props = $props();
</script>

<span class="relative inline-block shrink-0">
  <button
    type="button"
    aria-label={arrived ? name : `${name}, not on this device yet`}
    {...rest}
    class="relative grid size-16 cursor-pointer place-items-center overflow-hidden rounded-md border border-line bg-surface-2
      transition-transform duration-(--dur) ease-out active:scale-[0.96] {cls}"
  >
    {#if src}
      <img {src} alt="" draggable="false" class="size-full object-cover {arrived ? '' : 'opacity-70'}" />
    {:else}
      <Image class="size-6 text-faint" />
    {/if}
    {#if !arrived}
      <span class="absolute right-1 bottom-1 grid size-5 place-items-center rounded-full bg-pop text-muted shadow-card">
        <Cloud class="size-3" />
      </span>
    {/if}
  </button>
  {#if onremove}
    <button
      type="button"
      aria-label="Remove {name}"
      onclick={onremove}
      class="absolute -top-1.5 -right-1.5 grid size-6 cursor-pointer place-items-center rounded-full border border-line bg-pop text-muted shadow-card hover:text-ink"
    >
      <X class="size-3.5" />
    </button>
  {/if}
</span>
