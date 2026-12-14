<!--
  RescheduleLink: the red "Reschedule" at the right of the Overdue heading (Today and Upcoming).
  It opens the full When picker (time, Repeat and No date on; the Date sheet on a phone) and moves
  every Overdue Task there. See `rescheduleOverdue`.
-->
<script lang="ts">
  import { rescheduleOverdue } from './task-actions';
  import WhenHost from './WhenHost.svelte';

  let open = $state(false);
  let button = $state<HTMLButtonElement | null>(null);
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
  restoreFocus={() => button?.focus()}
  onchange={(next) => void rescheduleOverdue(next)}
/>
