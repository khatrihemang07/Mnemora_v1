import { commands, type RecordRef, type UndoResult } from '../ipc/bindings';
import { queryClient } from '../ipc/query-client';
import { unwrap } from '../ipc/unwrap';
import { savedTimeFormat } from '../settings/saved';
import { notifyAction, notifyError } from '../ui/toast';
import { undoOutcome } from './undo';

const refresh = () => {
  // A Next item the Undo took back shows open again: Reflections are read again too (not their
  // status, which only its own event updates). Only the queries on screen are fetched.
  void queryClient.invalidateQueries({
    queryKey: ['ai', 'reflections'],
    predicate: (query) => query.queryKey[2] !== 'status',
  });
  // The Undo wrote to Todo or Journal data: their views read again (only those on screen fetch).
  // No event does this: `activity_undo` only signals the widgets, so the shell's own key needs it.
  void queryClient.invalidateQueries({ queryKey: ['todo'] });
  void queryClient.invalidateQueries({ queryKey: ['journal'] });
  return queryClient.invalidateQueries({ queryKey: ['activity'] });
};

/** Undoes a change and tells the person what happened, with Redo or "Use ‹value› instead". */
export async function undoChange(
  record: RecordRef,
  what: string,
  options: { quiet?: boolean; onresult?: (result: UndoResult) => void } = {},
): Promise<UndoResult | null> {
  try {
    const result = await unwrap(commands.activityUndo(record));
    options.onresult?.(result);
    void refresh();
    if (!options.quiet) {
      const outcome = undoOutcome(result, what, savedTimeFormat());
      notifyAction(outcome.message, outcome.action.label, () => {
        if (outcome.action.kind === 'redo') void undoChange(result.new_record, what);
        else void useInstead(result.new_record, outcome.action.fields, what);
      });
    }
    return result;
  } catch (failure) {
    notifyError(failure instanceof Error ? failure.message : 'Could not undo that.');
    return null;
  }
}

/** Keeps the later values an Undo replaced, all of them as one ordinary change. */
export async function useInstead(
  undo: RecordRef,
  fields: readonly string[],
  what: string,
): Promise<void> {
  try {
    await unwrap(commands.activityUseInstead(undo, [...fields]));
    void refresh();
    notifyAction(`Kept your later change to “${what}”`, 'Undo', () => void undoChange(undo, what));
  } catch (failure) {
    notifyError(failure instanceof Error ? failure.message : 'Could not use that instead.');
  }
}
