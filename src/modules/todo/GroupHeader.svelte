<!--
  GroupHeader: the GroupLabel (small uppercase label and hairline) over a group of Tasks, with its
  count and, at the right, the group's actions (Overdue's "Reschedule"). `tone="danger"` is the red Overdue look. A Priority
  group (`priority` 1 to 3) wears the flag of that Priority; `icon="calendar-off"` marks the Inbox's
  "No date, in a List". On desktop the heading is the reference's: bold sentence case, no count, the
  hairline under the row (not beside the text) and the actions at the right. `sentence` writes the label as a heading line ("21 Dec · Today · Monday") instead of small caps.
-->
<script lang="ts">
  import type { Snippet } from 'svelte';
  import CalendarOff from '~icons/lucide/calendar-off';
  import Flag from '~icons/lucide/flag';
  import GroupLabel from '../../lib/ui/GroupLabel.svelte';
  import { viewport } from '../../lib/viewport.svelte';

  interface Props {
    label: string;
    count: number;
    tone?: 'plain' | 'danger';
    priority?: number;
    icon?: 'calendar-off';
    sentence?: boolean;
    actions?: Snippet;
    class?: string;
  }
  let { label, count, tone = 'plain', priority, icon, sentence = false, actions, class: cls = '' }: Props = $props();

  const FLAG: Record<number, string> = { 1: 'text-danger', 2: 'text-warning', 3: 'text-accent' };
</script>

<GroupLabel {tone} {actions} {sentence} underlined={!viewport.isPhone} class={cls}>
  {#if priority !== undefined}<Flag class="-mr-0.5 size-3 {FLAG[priority] ?? ''}" />{/if}
  {#if icon === 'calendar-off'}<CalendarOff class="-mr-0.5 size-3" />{/if}
  <!-- Not display:contents: a touch on its text would start a native pan and cancel the view swipe. -->
  <h2 class="inline">{label}</h2>
  {#if viewport.isPhone}<span class="font-medium tabular-nums">{count}</span>{/if}
</GroupLabel>
