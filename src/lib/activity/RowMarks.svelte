<!-- RowMarks: the small words after a row's change: "by AI" (linked to the Conversation or Reflection
     that made it) or "from Next". -->
<script lang="ts">
  import type { ActivityRowView } from '../ipc/bindings';
  import type { TimeFormat } from '../time/format';
  import { openInApp } from '../open-external';
  import { sourceMark } from './undo';

  let { row, timeFormat }: { row: ActivityRowView; timeFormat: TimeFormat } = $props();
  const mark = $derived(sourceMark(row, timeFormat));
</script>

{#if mark}
  {#if mark.link.kind === 'text'}
    <span data-source-mark>{mark.text}</span>
  {:else}
    <a
      href={mark.link.path}
      data-source-mark
      class="rounded-xs font-semibold text-(--hue-ai) hover:underline phone:-my-3 phone:inline-flex phone:min-h-11 phone:min-w-11 phone:items-center phone:justify-center"
      onclick={(e) => {
        e.stopPropagation();
        // A plain click goes through the router; a modified one keeps the browser's own way.
        if (e.button !== 0 || e.metaKey || e.ctrlKey || e.shiftKey || e.altKey) return;
        e.preventDefault();
        openInApp(e.currentTarget.getAttribute('href') ?? '/');
      }}
      onkeydown={(e) => e.stopPropagation()}
    >
      {mark.text}
    </a>
  {/if}
{/if}
