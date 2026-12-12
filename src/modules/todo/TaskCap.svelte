<!--
  TaskCap: the phone Task sheet's compact bar, shown through Sheet's `cap` once the sheet is full:
  the checkbox, the title on one line ending in "…", and ⋯. It covers the top of the sheet, which at full
  sits just under the status bar, and fades in (no pop) only once the title card has scrolled off the top (`shown`), with a hairline
  under it; until then it is inert, so the header row beneath stays tappable.
-->
<script lang="ts">
  import Ellipsis from '~icons/lucide/ellipsis';
  import IconButton from '../../lib/ui/IconButton.svelte';
  import TaskCheckbox from '../../lib/ui/TaskCheckbox.svelte';

  interface Props {
    shown: boolean;
    title: string;
    checked: boolean;
    wont: boolean;
    tone: 'plain' | 'p1' | 'p2' | 'p3' | 'overdue';
    label: string;
    onchange: () => void;
    onmore: (button: HTMLElement) => void;
  }
  let { shown, title, checked, wont, tone, label, onchange, onmore }: Props = $props();
</script>

<div
  inert={!shown}
  class="absolute inset-x-0 top-0 flex h-13 items-center gap-3 border-b border-line bg-pop pr-1 pl-4 transition-opacity duration-(--dur) ease-out
    {shown ? 'pointer-events-auto opacity-100' : 'pointer-events-none opacity-0'}"
>
  <TaskCheckbox {checked} {wont} {tone} {label} {onchange} />
  <span class="min-w-0 flex-1 truncate font-content text-base font-(weight:--display-weight)">{title}</span>
  <IconButton
    icon={Ellipsis}
    label="Task actions"
    class="size-11"
    onclick={(e) => onmore(e.currentTarget)}
  />
</div>
