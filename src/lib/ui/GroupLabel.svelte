<!--
  GroupLabel: the label over a group of rows, as the Journal's month divider has it: small uppercase
  text and a hairline across the rest of the column. `children` is the label (a Priority flag, a
  count); `actions` sit after the hairline at the right. `tone="danger"` is the red Overdue look. `sentence` sets the label as a plain heading line (larger, not capitals). `underlined` (Todo's desktop headings) is a bold sentence-case heading with its hairline under the row instead of beside the text, the `actions` at the right.
-->
<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { HTMLAttributes } from 'svelte/elements';

  interface Props extends Omit<HTMLAttributes<HTMLElement>, 'children'> {
    tone?: 'plain' | 'danger';
    sentence?: boolean;
    underlined?: boolean;
    class?: string;
    children: Snippet;
    actions?: Snippet;
  }
  let { tone = 'plain', sentence = false, underlined = false, class: cls = '', children, actions, ...rest }: Props = $props();
</script>

<div
  {...rest}
  class="flex items-center gap-2.5 {underlined ? 'border-b border-line' : 'after:h-px after:flex-1 after:bg-line'}
    {underlined ? 'pt-5 pb-1.5 text-sm font-semibold text-ink' : sentence ? 'pt-6 pb-1 text-sm font-semibold text-ink' : 'pt-7 pb-1 text-2xs font-semibold tracking-[0.08em] uppercase'}
    {underlined ? '' : tone === 'danger' ? 'text-danger' : sentence ? '' : 'text-faint'} {cls}"
>
  {@render children()}
  {#if actions}<div class="{underlined ? 'ml-auto' : 'order-last'} flex items-center gap-0.5 tracking-normal normal-case">{@render actions()}</div>{/if}
</div>
