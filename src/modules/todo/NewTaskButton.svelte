<!--
  NewTaskButton: the teal "New task" button in the top bar of Todo's pages, with Q beside it. It does
  what Q does: opens the capture box in place on this page, or the floating Quick add where the page
  has no "+ New task" row (Done). It is also Todo's `topBarAction`: the shell passes `ctx`, and on
  another Module's page (the Journal) it opens the floating Quick add (Inbox). In a narrow top bar only the icon and the key show (the label stays as aria-label and tooltip). Not shown on a phone,
  which has the rows and the tab bar.
-->
<script lang="ts">
  import Plus from '~icons/lucide/plus';
  import type { TopBarActionProps } from '../../lib/router';
  import { quickAdd } from './quick-add.svelte';

  // Without `ctx` it sits in Todo's own top bar.
  let { ctx }: Partial<TopBarActionProps> = $props();
</script>

<button
  type="button"
  aria-label="New task"
  title="New task"
  onclick={() => quickAdd.request(ctx?.isActive('/todo') ?? true)}
  class="flex h-7 shrink-0 cursor-pointer whitespace-nowrap items-center gap-1.5 rounded-sm bg-hue-todo pr-2 pl-2.5 text-xs font-semibold text-on-accent
    transition-[transform,filter] duration-(--dur) ease-out hover:brightness-110 active:scale-[0.96] phone:hidden"
>
  <Plus class="size-3.5" />
  <span class="@max-[40rem]:hidden">New task</span>
  <kbd class="ml-0.5 @max-[40rem]:ml-0 rounded-[4px] bg-[color-mix(in_oklch,var(--on-accent)_22%,transparent)] px-1 font-mono text-[0.68rem] leading-4">Q</kbd>
</button>
