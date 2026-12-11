<!--
  WhenTimeSheet: the phone Date sheet's "Add time" sheet. A "Type a time" field (9, 930p, 21:30, read
  by `timeSuggestions`) with its matches, then Morning / Afternoon / Evening / Night, and "No time"
  when one is set. A tap applies it to the Date sheet's pick (still saved only with Save) and closes.
-->
<script lang="ts">
  import Clock from '~icons/lucide/clock';
  import X from '~icons/lucide/x';
  import type { TimeFormat } from '../time/format';
  import Sheet from './Sheet.svelte';
  import SheetHeading from './SheetHeading.svelte';
  import { formatHm, timeSuggestions } from './when-time';

  interface Props {
    open: boolean;
    time: string | null;
    timeFormat: TimeFormat;
    onpick: (time: string | null) => void;
    onclose: () => void;
  }
  let { open, time, timeFormat, onpick, onclose }: Props = $props();

  const PARTS: [string, string][] = [
    ['Morning', '09:00'],
    ['Afternoon', '13:00'],
    ['Evening', '18:00'],
    ['Night', '21:00'],
  ];

  let text = $state('');
  let bad = $state(false);
  const matches = $derived(timeSuggestions(text));

  $effect(() => {
    if (open) {
      text = '';
      bad = false;
    }
  });

  function onkeydown(e: KeyboardEvent) {
    if (e.isComposing || e.key !== 'Enter') return;
    e.preventDefault();
    const first = matches[0];
    if (first) onpick(first);
    else bad = text.trim() !== '';
  }

  const row =
    'flex min-h-13 w-full cursor-pointer items-center gap-4 rounded-md px-3 text-left text-md text-ink transition-colors duration-(--dur) ease-out active:bg-active';
</script>

<Sheet {open} title="Add time" bare {onclose}>
  <div class="px-2 pt-5 pb-3">
    <SheetHeading>Add time</SheetHeading>
    <div class="mx-1 mb-2 flex min-h-12 items-center gap-3 rounded-full bg-active px-5">
      <Clock class="size-5 shrink-0 text-muted" />
      <input
        data-bare
        type="text"
        bind:value={text}
        oninput={() => (bad = false)}
        {onkeydown}
        aria-label="Type a time"
        placeholder="Type a time: 9, 930p, 21:30"
        autocomplete="off"
        autocapitalize="off"
        spellcheck="false"
        class="selectable min-w-0 flex-1 bg-transparent text-md text-ink outline-none placeholder:text-muted"
      />
    </div>
    {#if matches.length > 0}
      <div role="listbox" aria-label="Matching times">
        {#each matches as m, i (m)}
          <button type="button" role="option" aria-selected={i === 0} onclick={() => onpick(m)} class="{row} {i === 0 ? 'bg-active' : ''}">
            <Clock class="size-5 text-muted" /><span>{formatHm(m, timeFormat)}</span>
          </button>
        {/each}
      </div>
    {:else if bad || text.trim()}
      <p class="px-4 py-3 text-base text-muted">Not a time we can read</p>
    {/if}
    {#each PARTS as [name, hm] (hm)}
      <button type="button" onclick={() => onpick(hm)} class={row}>
        <Clock class="size-5 text-muted" />
        <span class="flex-1">{name}</span>
        <span class="text-base text-muted tabular-nums">{formatHm(hm, timeFormat)}</span>
      </button>
    {/each}
    {#if time}
      <button type="button" onclick={() => onpick(null)} class={row}>
        <X class="size-5 text-muted" /><span>No time</span>
      </button>
    {/if}
  </div>
</Sheet>
