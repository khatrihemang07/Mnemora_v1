<!--
  HistorySection: what happened to a Task: its Activity rows, as readable lines from Rust ("Due date Thu 22 Oct → Fri
  23 Oct"). The latest line shows; "Show all N" unfolds the rest. Read-only. `plain` is the phone's History
  sheet: no heading and every line.
-->
<script lang="ts">
  import { createQuery } from '@tanstack/svelte-query';
  import HistoryIcon from '~icons/lucide/history';
  import { kindIcon } from '../../lib/activity/kind-icons';
  import { optionsQuery } from '../../lib/activity/queries';
  import { DOT, originText } from '../../lib/activity/rows';
  import { todoClock } from './clock.svelte';
  import { stampLabel } from './dates';
  import { todoPrefs } from './prefs.svelte';
  import { historyQuery } from './queries';

  let { taskId, plain = false }: { taskId: string; plain?: boolean } = $props();

  // An emoji glyph is wider than its advance and runs into the word after it: give it room.
  const EMOJI = /(\p{Extended_Pictographic}\uFE0F?)/u;
  const EMOJI_ONLY = /^\p{Extended_Pictographic}\uFE0F?$/u;

  const history = createQuery(() => historyQuery(taskId));
  const options = createQuery(() => optionsQuery);
  const lines = $derived(history.data?.days.flatMap((d) => d.rows) ?? []);
  let all = $state(false);
  const shown = $derived(all || plain ? lines : lines.slice(0, 1));
</script>

<section aria-label="History" class="flex flex-col gap-0.5">
  {#if !plain}
  <h3 class="mb-0.5 flex items-center gap-1.5 text-[0.69rem] font-semibold tracking-[0.07em] text-faint uppercase">
    <HistoryIcon class="size-3.5" />History
    {#if lines.length > 1}
      <button
        type="button"
        onclick={() => (all = !all)}
        class="ml-auto cursor-pointer rounded-sm px-1.5 py-0.5 text-xs font-semibold tracking-normal text-hue-todo normal-case transition-colors duration-(--dur) ease-out hover:bg-hover"
      >
        {all ? 'Hide' : `Show all ${lines.length}`}
      </button>
    {/if}
  </h3>
  {/if}
  {#each shown as line (line.key)}
    {@const Icon = kindIcon(line.item.module, line.kind)}
    {@const tags = originText(line)}
    <div class="grid grid-cols-[1.1rem_1fr_auto] items-baseline gap-x-2 px-1 text-[0.78rem] text-muted">
      <Icon class="size-3.5 translate-y-0.5 text-faint" />
      <span class="[overflow-wrap:anywhere]">
        {#each line.line.split(EMOJI) as part, i (i)}{#if EMOJI_ONLY.test(part)}<span class="mr-[0.22em]">{part}</span>{:else}{part}{/if}{/each}{#if tags}<span class="text-faint">{DOT}{tags}</span>{/if}
      </span>
      <small class="text-[0.72rem] whitespace-nowrap text-faint">
        {stampLabel(line.at, todoClock.today, todoPrefs.timeFormat)}
      </small>
    </div>
  {:else}
    {#if !history.isPending}<p class="px-1 text-[0.78rem] text-faint">No changes yet</p>{/if}
  {/each}
</section>
