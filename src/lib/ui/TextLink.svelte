<!--
  TextLink: an action that reads as text, not as a button: the line of a row that opens something,
  or "Try now" at the end of a sentence. It wraps like text and underlines on hover; `class` adds
  the look of the sentence around it (size, weight, an always-on underline).
-->
<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { HTMLButtonAttributes } from 'svelte/elements';

  interface Props extends Omit<HTMLButtonAttributes, 'children'> {
    children: Snippet;
  }

  let { children, class: cls = '', ...rest }: Props = $props();
</script>

<button
  type="button"
  class="cursor-pointer rounded-sm text-left text-ink hover:underline hover:decoration-line-strong hover:underline-offset-2 {cls}"
  {...rest}
>
  {@render children()}
</button>
