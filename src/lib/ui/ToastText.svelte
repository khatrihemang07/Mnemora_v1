<!--
  ToastText: the words of a toast that has an underlined part (toast.ts `ToastPart`). A `link` with
  an `onClick` is a text button (the List name in "Task added to Inbox" opens that List); without
  one it is only underlined (the date in "Date updated to Tomorrow").
-->
<script lang="ts">
  import type { ToastPart } from './toast';

  let { parts }: { parts: ToastPart[] } = $props();
</script>

{#each parts as part}
  {#if typeof part === 'string'}
    {part}
  {:else if part.onClick}
    <button type="button" class="cursor-pointer underline underline-offset-2" onclick={part.onClick}>
      {part.link}
    </button>
  {:else}
    <span class="underline underline-offset-2">{part.link}</span>
  {/if}
{/each}
