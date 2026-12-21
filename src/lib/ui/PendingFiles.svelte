<!--
  PendingFiles: the files waiting to be sent, as chips above the send row (picture or icon · name ·
  size · ✕). A file still being read shows a spinner; one over the limit shows its error and will
  not be sent. Draws nothing when there are none. Past two rows the chips scroll, a whole row at a time, so the text box stays in view. The state lives in a `PendingFiles` class
  (`src/lib/attachments/pending.svelte.ts`), shared with the paperclip and the paste handler.
-->
<script lang="ts">
  import { chipPicture, type PendingFiles as PendingState } from '../attachments/pending.svelte';
  import AttachmentChip from './AttachmentChip.svelte';

  let { pending, class: cls = '' }: { pending: PendingState; class?: string } = $props();
</script>

{#if pending.items.length > 0}
  <ul aria-label="Files to send" class="flex max-h-25 snap-y snap-mandatory scroll-py-0.5 flex-wrap gap-2 overflow-y-auto overscroll-contain p-0.5 {cls}">
    {#each pending.items as item (item.key)}
      <li class="min-w-0 max-w-full snap-start">
        <AttachmentChip
          name={item.name}
          mime={item.staged?.mime ?? item.mime}
          size={item.size}
          picture={chipPicture(item)}
          busy={item.state === 'importing'}
          error={item.error}
          tabindex={-1}
          onremove={() => pending.remove(item.key)}
        />
      </li>
    {/each}
  </ul>
{/if}
