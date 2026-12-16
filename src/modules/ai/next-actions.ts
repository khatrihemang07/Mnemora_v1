import {
  commands,
  type LocalContext,
  type NextItem,
  type ReflectionKind,
} from '../../lib/ipc/bindings';
import { queryClient } from '../../lib/ipc/query-client';
import { unwrap } from '../../lib/ipc/unwrap';
import { notifyError, notifyUndo } from '../../lib/ui/toast';
import { routeForLink } from '../../shell/deep-links';
import { moduleContext } from '../../shell/module-context';
import { modules } from '../../shell/registry';
import { nextLink } from './next-items';
import { aiKeys, reflectionOptions } from './queries';
import { entryDateOf } from './reflection-text';

/**
 * Opens what a Next item is about. An Entry's Page comes from the Sources of the Reflection the item
 * is in (read once and kept); an Entry not among them opens the Journal.
 */
export async function openNextItem(
  item: NextItem,
  from: { kind: ReflectionKind; start: string },
): Promise<void> {
  let date: string | null = null;
  if (item.source_module === 'journal') {
    try {
      const reflection = await queryClient.ensureQueryData(
        reflectionOptions(from.kind, from.start),
      );
      date = reflection ? entryDateOf(item, reflection.sources) : null;
    } catch {
      date = null;
    }
  }
  const link = nextLink(item, date);
  if (link) moduleContext.navigate(routeForLink(link, modules));
}

/** Dismisses a Next item at once and offers Undo, merging several dismissals into one toast. */
export async function dismissNextItem(item: NextItem, today: string): Promise<void> {
  const key = item.key;
  if (!key) return;
  const refresh = () => queryClient.invalidateQueries({ queryKey: aiKeys.reflections });
  try {
    await unwrap(commands.aiNextDismiss(key, today));
  } catch (failure) {
    notifyError(failure instanceof Error ? failure.message : 'Could not dismiss that.');
    return;
  }
  void refresh();
  notifyUndo(
    'Dismissed from Next',
    () => {
      void unwrap(commands.aiNextUndismiss(key, true)).then(refresh);
    },
    { group: 'next-dismiss', many: (n) => `${n} dismissed from Next` },
  );
}

/** "Try now": makes what is due at once, and refreshes the status and the lists. */
export async function tryReflectionsNow(context: LocalContext): Promise<void> {
  try {
    const result = await unwrap(commands.aiReflectionsTryNow(context));
    queryClient.setQueryData(aiKeys.reflectionStatus, result);
    void queryClient.invalidateQueries({ queryKey: aiKeys.reflections });
  } catch (failure) {
    notifyError(failure instanceof Error ? failure.message : 'Could not try now.');
  }
}
