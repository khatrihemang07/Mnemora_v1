<!--
  NewEntryButton: the "New entry" button in the Journal's colour, with N beside it. It is the Journal's
  `topBarAction`: the shell passes `ctx`, and on another Module's page it opens the New entry sheet
  in place. Todo's own top bar places it too. In a narrow top bar only the icon and the key show (the label stays as aria-label and tooltip). Not shown on a phone, which has the Journal tab's long-press.
-->
<script lang="ts">
  import PenLine from '~icons/lucide/pen-line';
  import type { TopBarActionProps } from '../../lib/router';
  import { newEntry } from './new-entry.svelte';

  // Without `ctx` it sits in a page that is not the Journal.
  let { ctx }: Partial<TopBarActionProps> = $props();
</script>

<button
  type="button"
  aria-label="New entry"
  title="New entry"
  onclick={() => newEntry.request(ctx?.isActive('/journal') ?? false)}
  class="flex h-7 shrink-0 cursor-pointer whitespace-nowrap items-center gap-1.5 rounded-sm bg-hue-journal pr-2 pl-2.5 text-xs font-semibold text-on-accent
    transition-[transform,filter] duration-(--dur) ease-out hover:brightness-110 active:scale-[0.96] phone:hidden"
>
  <PenLine class="size-3.5" />
  <span class="@max-[40rem]:hidden">New entry</span>
  <kbd class="ml-0.5 @max-[40rem]:ml-0 rounded-[4px] bg-[color-mix(in_oklch,var(--on-accent)_22%,transparent)] px-1 font-mono text-[0.68rem] leading-4">N</kbd>
</button>
