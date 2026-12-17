<!--
  ReflectionsHost: mounted by the shell for as long as the AI Module is on (its `overlay`). It tells
  Rust the device's calendar once at start and again when the day changes, so the scheduler runs,
  and it keeps every Reflection query current from the Reflections event. It draws nothing.
-->
<script lang="ts">
  import { onMount } from 'svelte';
  import { commands, events } from '../../lib/ipc/bindings';
  import { queryClient } from '../../lib/ipc/query-client';
  import { unwrap } from '../../lib/ipc/unwrap';
  import { applyReflectionsEvent } from './reflections-events';
  import { useLocalContext } from './reflections-local.svelte';

  const local = useLocalContext();

  // A new day wakes the loop (it makes the Day that just ended); the first run starts it.
  $effect(() => {
    void local.today;
    void local.weekStart;
    void unwrap(commands.aiReflectionsStart(local.context())).catch(() => {
      // Quiet: Reflections never raise a banner. The status says why when it matters.
    });
  });

  onMount(() => {
    let stop: (() => void) | undefined;
    let disposed = false;
    // Back in front (the phone resumed the app): wake the loop, so a Backlog left waiting for a
    // Provider the suspension cut off goes on at once instead of at the next retry.
    const shown = () => {
      if (document.visibilityState !== 'visible') return;
      void unwrap(commands.aiReflectionsStart(local.context())).catch(() => {});
    };
    document.addEventListener('visibilitychange', shown);
    void events.aiReflectionsEvent
      .listen(({ payload }) => applyReflectionsEvent(queryClient, payload))
      .then((unlisten) => {
        if (disposed) unlisten();
        else stop = unlisten;
      });
    return () => {
      disposed = true;
      document.removeEventListener('visibilitychange', shown);
      stop?.();
    };
  });
</script>
