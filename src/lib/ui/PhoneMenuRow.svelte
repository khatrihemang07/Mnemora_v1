<!--
  PhoneMenuRow: one choice in a `PhoneMenu`: its icon and label (the children). `checked` makes it one
  of a set of choices (a radio item); `tick` is the colour class of the tick shown on the checked row,
  left out where the menu has none.
-->
<script lang="ts">
  import type { Snippet } from 'svelte';
  import Check from '~icons/lucide/check';

  interface Props {
    onclick: () => void;
    checked?: boolean;
    tick?: string;
    class?: string;
    children: Snippet;
  }
  let { onclick, checked, tick, class: cls = '', children }: Props = $props();
</script>

<button
  type="button"
  role={checked === undefined ? 'menuitem' : 'menuitemradio'}
  aria-checked={checked}
  {onclick}
  class="flex min-h-12 w-full flex-none cursor-pointer items-center gap-3.5 px-5 text-left text-md text-ink active:bg-active {cls}"
>
  {@render children()}
  {#if checked && tick}<Check class="ml-auto size-4 shrink-0 {tick}" />{/if}
</button>
