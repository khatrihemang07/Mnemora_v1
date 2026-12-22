<!--
  ToastText: the words of a toast that has an underlined part (toast.ts `ToastPart`). A `link` with
  an `onClick` is a text button (the List name in "Task added to Inbox" opens that List); without
  one it is only underlined (the date in "Date updated to Tomorrow"). A link too long for the toast is
  cut with an ellipsis, as a `cut` name is; the words around it stay whole. On Mac and web the cut box
  is then narrowed to end at its ellipsis (`fit-text.ts`), so no gap is left before what follows.
-->
<script lang="ts">
  import { viewport } from '../viewport.svelte';
  import { fitCut } from './fit-text';
  import type { ToastPart } from './toast';

  let { parts }: { parts: ToastPart[] } = $props();

  /** Fits a name once the line is laid out, and again when its words change (a merged toast). */
  const fit = (words: string) => (el: HTMLElement) => {
    if (viewport.isPhone || !words) return;
    const frame = requestAnimationFrame(() => fitCut(el));
    return () => cancelAnimationFrame(frame);
  };
</script>

<!-- One line: a long name gives way with an ellipsis of its own, so it stays readable and a link. -->
<span class="flex min-w-0 items-baseline">
  {#each parts as part}
    {#if typeof part === 'string'}
      <span class="shrink-0 whitespace-pre">{part}</span>
    {:else if 'cut' in part}
      <span class="min-w-0 truncate whitespace-pre" {@attach fit(part.cut)}>{part.cut}</span>
    {:else if part.onClick}
      <button type="button" class="min-w-0 cursor-pointer truncate underline underline-offset-2" title={part.link} onclick={part.onClick} {@attach fit(part.link)}>{part.link}</button>
    {:else}
      <span class="min-w-0 truncate underline underline-offset-2" {@attach fit(part.link)}>{part.link}</span>
    {/if}
  {/each}
</span>
