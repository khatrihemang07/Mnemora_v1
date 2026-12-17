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
  import { aiKeys } from './queries';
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
    void events.aiReflectionsEvent
      .listen(({ payload }) => {
        queryClient.setQueryData(aiKeys.reflectionStatus, payload.status);
        // A made Reflection changes periods, marks and Next; any event may change the Backlog's rows.
        if (payload.made !== null) void queryClient.invalidateQueries({ queryKey: aiKeys.reflections });
        else void queryClient.invalidateQueries({ queryKey: aiKeys.backlog });
      })
      .then((unlisten) => {
        if (disposed) unlisten();
        else stop = unlisten;
      });
    return () => {
      disposed = true;
      stop?.();
    };
  });
</script>
