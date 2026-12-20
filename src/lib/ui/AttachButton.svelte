<!--
  AttachButton: the paperclip in a composer. On Mac it opens the file picker; on a phone a menu of
  Photos · Camera · File. It never takes focus, so a keyboard that is up stays up. The picked files
  join `pending` (and are imported at once). The pickers come from the adapter
  (`src/lib/attachments/adapter.ts`), which the native shell replaces.
-->
<script lang="ts">
  import Camera from '~icons/lucide/camera';
  import FileIcon from '~icons/lucide/file';
  import Image from '~icons/lucide/image';
  import Paperclip from '~icons/lucide/paperclip';
  import type { PickKind } from '../attachments/adapter';
  import type { PendingFiles } from '../attachments/pending.svelte';
  import { viewport } from '../viewport.svelte';
  import IconButton from './IconButton.svelte';
  import PhoneMenu from './PhoneMenu.svelte';
  import PhoneMenuRow from './PhoneMenuRow.svelte';

  let {
    pending,
    size = 'md',
    class: cls = '',
  }: { pending: PendingFiles; size?: 'sm' | 'md'; class?: string } = $props();

  let menuOpen = $state(false);
  let button = $state<HTMLButtonElement | null>(null);

  const choose = (kind: PickKind) => {
    menuOpen = false;
    void pending.pick(kind);
  };
</script>

<IconButton
  bind:ref={button}
  icon={Paperclip}
  label="Attach a file"
  {size}
  class={cls}
  aria-haspopup={viewport.isPhone ? 'menu' : undefined}
  aria-expanded={viewport.isPhone ? menuOpen : undefined}
  onpointerdown={(e) => e.preventDefault()}
  onclick={() => (viewport.isPhone ? (menuOpen = !menuOpen) : choose('any'))}
/>
{#if viewport.isPhone}
  <PhoneMenu bind:open={menuOpen} anchor={button} label="Attach">
    <PhoneMenuRow onclick={() => choose('photos')}><Image class="size-5 text-muted" />Photos</PhoneMenuRow>
    <PhoneMenuRow onclick={() => choose('camera')}><Camera class="size-5 text-muted" />Camera</PhoneMenuRow>
    <PhoneMenuRow onclick={() => choose('any')}><FileIcon class="size-5 text-muted" />File</PhoneMenuRow>
  </PhoneMenu>
{/if}
