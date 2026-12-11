<!--
  SheetHeading: the large heading of a phone sheet that lays itself out (`bare`): "Date", "Priority",
  "Comments", in the content font at `text-2xl`. The Sheet's own title stays for screen readers, so
  this one is hidden from them.
-->
<script lang="ts">
  import type { Snippet } from 'svelte';
  let { children, class: cls = '' }: { children: Snippet; class?: string } = $props();
</script>

<p aria-hidden="true" class="px-3 pt-1 pb-2 font-content text-2xl leading-tight font-(weight:--display-weight) text-ink {cls}">
  {@render children()}
</p>
