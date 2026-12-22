<!--
  ToastText: the words of a toast that has an underlined part (toast.ts `ToastPart`). A `link` with
  an `onClick` is a text button (the List name in "Task added to Inbox" opens that List); without
  one it is only underlined (the date in "Date updated to Tomorrow"). A link too long for the toast is
  cut with an ellipsis, as a `cut` name is; the words around it stay whole.
-->
<script lang="ts">
  import type { ToastPart } from './toast';

  let { parts }: { parts: ToastPart[] } = $props();
</script>

<!-- One line: a long name gives way with an ellipsis of its own, so it stays readable and a link. -->
<span class="flex min-w-0 items-baseline">
  {#each parts as part}
    {#if typeof part === 'string'}
      <span class="shrink-0 whitespace-pre">{part}</span>
    {:else if 'cut' in part}
      <span class="min-w-0 truncate whitespace-pre">{part.cut}</span>
    {:else if part.onClick}
      <button type="button" class="min-w-0 cursor-pointer truncate underline underline-offset-2" title={part.link} onclick={part.onClick}>{part.link}</button>
    {:else}
      <span class="min-w-0 truncate underline underline-offset-2">{part.link}</span>
    {/if}
  {/each}
</span>
