<!--
  ActivitySearch: the search view at the top of Activity's column, opened by the top bar's search
  toggle (⌘F, or /): a field with a search icon and a clear ×, then the date range chip, like the
  Journal's search. The feed below is the results: what is typed reaches `onwords` once typing
  pauses. Esc clears the words, then closes. Closing (the toggle too) drops the words and the range.
-->
<script lang="ts">
  import { onMount, untrack } from 'svelte';
  import Search from '~icons/lucide/search';
  import X from '~icons/lucide/x';
  import { useSpellcheck } from '../../lib/settings/spellcheck';
  import { SEARCH_DEBOUNCE_MS } from '../../lib/timing';
  import type { SearchRange } from '../../lib/time/search-range';
  import type { WeekStart } from '../../lib/ui/calendar';
  import IconButton from '../../lib/ui/IconButton.svelte';
  import Input from '../../lib/ui/Input.svelte';
  import SearchRangeChip from '../../lib/ui/SearchRangeChip.svelte';

  interface Props {
    /** The words the feed is filtered by now. */
    words: string;
    range: SearchRange | null;
    today: string;
    weekStart: WeekStart;
    onwords: (words: string) => void;
    onrange: (range: SearchRange | null) => void;
    /** Esc on an empty field. */
    onclose: () => void;
  }
  let { words, range, today, weekStart, onwords, onrange, onclose }: Props = $props();

  const spellcheck = useSpellcheck();
  let fieldBox = $state<HTMLElement | null>(null);
  let typed = $state(untrack(() => words));

  /** Focuses the field; `select` also selects its text (⌘F while search is already open). */
  export function focus(select = true) {
    const input = fieldBox?.querySelector('input');
    input?.focus();
    if (select) input?.select();
  }
  onMount(() => focus(false));

  // What is typed reaches the page once typing pauses; Clear (or anything else that empties the
  // page's words) empties the field.
  $effect(() => {
    const next = typed;
    if (next === untrack(() => words)) return;
    const timer = setTimeout(() => onwords(next), SEARCH_DEBOUNCE_MS);
    return () => clearTimeout(timer);
  });
  $effect(() => {
    const next = words;
    untrack(() => {
      if (next !== typed) typed = next;
    });
  });

  function onkeydown(e: KeyboardEvent) {
    if (e.isComposing || e.key !== 'Escape') return;
    e.preventDefault();
    e.stopPropagation();
    if (typed === '') {
      onclose();
      return;
    }
    typed = '';
    onwords('');
  }
</script>

<div class="flex items-center gap-2" data-activity-search>
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div bind:this={fieldBox} class="relative min-w-0 flex-1" {onkeydown}>
    <Search class="pointer-events-none absolute top-1/2 left-3 size-4 -translate-y-1/2 text-faint" />
    <Input
      bind:value={typed}
      label="Search Activity"
      placeholder="Search Activity"
      autocorrect="on"
      autocapitalize="off"
      spellcheck={spellcheck.on}
      enterkeyhint="search"
      style="padding-inline: 2.25rem"
    />
    {#if typed !== ''}
      <IconButton
        icon={X}
        label="Clear search"
        size="xs"
        variant="quiet"
        class="absolute top-1/2 right-2 -translate-y-1/2"
        onclick={() => {
          typed = '';
          onwords('');
          focus(false);
        }}
      />
    {/if}
  </div>
  <SearchRangeChip
    {range}
    {today}
    {weekStart}
    hue="--hue-settings"
    onchange={onrange}
    onrestorefocus={() => focus(false)}
  />
</div>
