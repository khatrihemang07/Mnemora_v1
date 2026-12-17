<!-- RowMarks: the small words after a row's change: "by AI" (linked to the Conversation or Reflection
     that made it) or "from Next". -->
<script lang="ts">
  import type { ActivityRowView } from '../ipc/bindings';
  import { sourceMark } from './undo';

  let { row }: { row: ActivityRowView } = $props();
  const mark = $derived(sourceMark(row));
</script>

{#if mark}
  {#if mark.link.kind === 'text'}
    <span data-source-mark>{mark.text}</span>
  {:else}
    <a
      href={mark.link.path}
      data-source-mark
      class="rounded-xs font-semibold text-(--hue-ai) hover:underline"
      onclick={(e) => e.stopPropagation()}
      onkeydown={(e) => e.stopPropagation()}
    >
      {mark.text}
    </a>
  {/if}
{/if}
