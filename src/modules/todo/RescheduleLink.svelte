<!--
  RescheduleLink: the red "Reschedule" at the right of the Overdue heading (Today and Upcoming).
  It opens the full When picker (time, Repeat and No date on; the Date sheet on a phone) and moves
  every Overdue Task there, once: on a day, No date or typed words (and Save on the phone). Time and
  Repeat picks only change the draft, so day, time and Repeat can be set together. See
  `rescheduleOverdue`.
-->
<script lang="ts">
  import { untrack } from 'svelte';
  import type { Task } from '../../lib/ipc/bindings';
  import type { WhenValue } from '../../lib/ui/WhenPicker.svelte';
  import { rescheduleOverdue } from './task-actions';
  import WhenHost from './WhenHost.svelte';

  /** The Overdue Tasks on show, so the desktop's Undo can put their dates back. */
  let { tasks = [] }: { tasks?: Task[] } = $props();

  const EMPTY: WhenValue = { date: null, time: null, repeat: null };
  let open = $state(false);
  let button = $state<HTMLButtonElement | null>(null);
  // The picker is controlled and reports every Time and Repeat pick, which must not move anything
  // yet: they are kept here as the draft the picker shows.
  let draft = $state<WhenValue>(EMPTY);
  let sent = false;

  function commit(next: WhenValue) {
    if (sent) return;
    sent = true;
    void rescheduleOverdue(next, tasks);
  }

  $effect(() => {
    if (open) {
      untrack(() => {
        draft = EMPTY;
        sent = false;
      });
    } else {
      // Closed some other way (Esc, outside click): a draft with a day counts, one without moves nothing.
      untrack(() => {
        if (draft.date) commit(draft);
        // Clean for the next opening, which reads the value as it starts.
        draft = EMPTY;
      });
    }
  });
</script>

<button
  type="button"
  bind:this={button}
  class="cursor-pointer rounded-sm px-1.5 py-0.5 text-xs font-semibold text-danger transition-colors duration-(--dur) ease-out hover:bg-hover"
  onclick={() => (open = true)}
>
  Reschedule
</button>
<WhenHost
  bind:open
  anchor={button}
  title="Reschedule"
  value={draft}
  alwaysClear
  restoreFocus={() => button?.focus()}
  onchange={(next) => (draft = next)}
  ondone={commit}
/>
