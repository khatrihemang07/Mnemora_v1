<!--
  CaptureSuggestions: the Lists the capture box offers while a `#` is being typed, with "New list"
  for an unknown name. The box keeps the focus and the keys (↑ ↓, Enter, Tab); `index` is the one
  they are on.
-->
<script lang="ts">
  import ListPlus from '~icons/lucide/list-plus';
  import type { Suggestion } from './capture';
  import ListGlyph from './ListGlyph.svelte';

  let {
    suggestions,
    index,
    onaccept,
  }: { suggestions: Suggestion[]; index: number; onaccept: (s: Suggestion) => void } = $props();
</script>

<div
  id="capture-lists"
  role="listbox"
  aria-label="Lists"
  class="my-1 flex w-60 max-w-full flex-col rounded-sm border border-line bg-pop p-1 shadow-pop"
>
  {#each suggestions as s, i (s.kind === 'list' ? s.id : 'new')}
    <button
      type="button"
      id="capture-list-{i}"
      role="option"
      aria-selected={i === index}
      onpointerdown={(e) => e.preventDefault()}
      onclick={() => onaccept(s)}
      class="flex h-8 w-full cursor-pointer items-center gap-2 rounded-sm px-2 text-left text-sm text-ink
        transition-colors duration-(--dur) ease-out hover:bg-hover {i === index ? 'bg-hover' : ''}"
    >
      {#if s.kind === 'list'}
        <ListGlyph emoji={s.emoji} />
        <span class="min-w-0 flex-1 truncate">{s.name}</span>
      {:else}
        <ListPlus class="size-4 text-hue-todo" />
        <span class="min-w-0 flex-1 truncate">New list “{s.name}”</span>
      {/if}
    </button>
  {/each}
</div>
