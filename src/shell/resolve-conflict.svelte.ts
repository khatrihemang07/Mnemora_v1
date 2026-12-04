import { resolvePathOf } from '../lib/activity/rows';
import type { ActivityRowView } from '../lib/ipc/bindings';
import { notifyAction } from '../lib/ui/toast';
import { useEnabledModules } from './enabled.svelte';
import { moduleContext } from './module-context';

/**
 * The Resolve link of a Conflict row: opens that Conflict in Sync. While Sync is off its pages are
 * not reachable (the shell would send the person Home), so a notice says why and offers Settings.
 * Call during component setup.
 */
export function useResolveConflict(): (row: Pick<ActivityRowView, 'conflict'>) => void {
  const enabled = useEnabledModules();
  return (row) => {
    if (enabled.list.some((m) => m.id === 'sync')) {
      moduleContext.navigate(resolvePathOf(row));
      return;
    }
    notifyAction('Sync is off, so this Conflict can’t be opened', 'Settings', () =>
      moduleContext.navigate('/settings'),
    );
  };
}
