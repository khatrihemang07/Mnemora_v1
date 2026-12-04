<!--
  EmptyLine: the quiet grey line of a section that is empty (a Todo view, a filtered list, a day with
  nothing) saying what to do next. A page that has never had anything uses EmptyState instead; never
  put either in a Card.
-->
<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { HTMLAttributes } from 'svelte/elements';
  interface Props extends Omit<HTMLAttributes<HTMLElement>, 'children'> {
    class?: string;
    children: Snippet;
  }
  let { class: cls = '', children, ...rest }: Props = $props();
</script>

<p {...rest} class="pt-1.5 pb-0.5 font-content text-sm leading-normal text-faint {cls}">{@render children()}</p>
