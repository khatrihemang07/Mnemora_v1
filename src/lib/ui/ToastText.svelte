<!--
  ToastText: the words of a toast that has an underlined part (toast.ts `ToastPart`). A `link` with
  an `onClick` is a text button (the List name in "Task added to Inbox" opens that List); without
  one it is only underlined (the date in "Date updated to Tomorrow"). A link too long for the toast is
  cut with an ellipsis, as a `cut` name is; the words around it stay whole. On Mac and web the toast is
  one line and the cut box is narrowed to end at its ellipsis, so no gap is left before what follows;
  on the phone the words wrap to two lines and the name is shortened only past those (`fit-text.ts`).
-->
<script lang="ts">
  import { viewport } from '../viewport.svelte';
  import { fitCut, fitLines } from './fit-text';
  import type { ToastPart } from './toast';

  let { parts }: { parts: ToastPart[] } = $props();

  /** Fits a name once the line is laid out, and again when its words change (a merged toast). */
  const fit = (words: string) => (el: HTMLElement) => {
    if (!words) return;
    const frame = requestAnimationFrame(() => {
      if (!viewport.isPhone) return fitCut(el);
      const box = el.closest('[data-title]');
      if (box) fitLines(box, el, words);
    });
    return () => cancelAnimationFrame(frame);
  };

  /** The phone's words run on and wrap; Mac and web keep one line whose name gives way. */
  const phone = $derived(viewport.isPhone);
  const plain = $derived(phone ? 'whitespace-pre-wrap' : 'shrink-0 whitespace-pre');
  const name = $derived(phone ? 'wrap-anywhere whitespace-pre-wrap' : 'min-w-0 truncate');
</script>

<!-- One line on Mac and web: a long name gives way with an ellipsis of its own, so it stays readable and a link. -->
<span class={phone ? '' : 'flex min-w-0 items-baseline'}>
  {#each parts as part}
    {#if typeof part === 'string'}
      <span class={plain}>{part}</span>
    {:else if 'cut' in part}
      <span class="{name} {phone ? '' : 'whitespace-pre'}" {@attach fit(part.cut)}>{part.cut}</span>
    {:else if part.onClick}
      <button type="button" class="{name} cursor-pointer text-left underline underline-offset-2" title={part.link} onclick={part.onClick} {@attach fit(part.link)}>{part.link}</button>
    {:else}
      <span class="{name} underline underline-offset-2" {@attach fit(part.link)}>{part.link}</span>
    {/if}
  {/each}
</span>
