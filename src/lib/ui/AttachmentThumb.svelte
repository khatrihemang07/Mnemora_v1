<!--
  AttachmentThumb: an image Attachment as a rounded square (like a photo in a chat), the picture
  cropped to fill it. `arrived` false is a file still on its way from another device: the thumbnail
  (or a blank tile when even that has not come) wears a small cloud badge. Tapping or clicking is
  `onclick`; `onremove` adds a small round ✕ at the corner (an Attachment being edited out).
  `src` is the thumbnail's URL; a pending file that is still importing shows its own preview.
  `natural` draws the picture whole, in a box of that size (narrower columns shrink it in proportion);
  null is a picture of unknown size, capped at 290px tall.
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
    natural?: { width: number; height: number } | null;
    class?: string;
  }
  let { src, name, arrived = true, onremove, natural, class: cls = '', ...rest }: Props = $props();
  // With no picture to show there is nothing to size: the tile stands in.
  const whole = $derived(natural !== undefined && src !== null);
</script>

<span class="relative inline-block shrink-0 {whole ? 'max-w-full' : ''}">
  <button
    type="button"
    aria-label={arrived ? name : `${name}, not on this device yet`}
    {...rest}
    class="relative grid cursor-pointer place-items-center overflow-hidden bg-surface-2
      transition-transform duration-(--dur) ease-out active:scale-[0.96]
      {whole ? 'max-w-full rounded-[6px]' : 'size-16 rounded-md border border-line'} {cls}"
    style:width={whole && natural ? `${natural.width}px` : undefined}
    style:aspect-ratio={whole && natural ? `${natural.width} / ${natural.height}` : undefined}
  >
    {#if src}
      <img
        {src}
        alt=""
        draggable="false"
        class="{whole && !natural ? 'max-h-72.5 max-w-full' : 'size-full object-cover'} {arrived ? '' : 'opacity-70'}"
      />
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
