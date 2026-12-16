import { createQuery } from '@tanstack/svelte-query';
import type { LocalContext } from '../../lib/ipc/bindings';
import { readCore } from '../../lib/settings/core';
import { settingsQuery } from '../../lib/settings/queries';
import { clock } from '../../lib/time/clock.svelte';
import { localContext } from './local-context';

/**
 * The device's calendar for the Reflection commands, for a component to call while it initialises.
 * `today` and `weekStart` change only when the day or the setting does (the clock ticks every
 * second); `context()` is the full `LocalContext` at the moment it is called.
 */
export function useLocalContext() {
  const settings = createQuery(() => settingsQuery);
  const core = $derived(readCore(settings.data?.values));
  $effect(() => clock.subscribe());
  const today = $derived(localContext(clock.now, core.weekStart, '').today);
  return {
    get today(): string {
      return today;
    },
    get weekStart(): 'mon' | 'sun' {
      return core.weekStart;
    },
    get timeFormat(): '24h' | '12h' {
      return core.timeFormat;
    },
    context(): LocalContext {
      return localContext(
        new Date(),
        core.weekStart,
        Intl.DateTimeFormat().resolvedOptions().timeZone,
      );
    },
  };
}
