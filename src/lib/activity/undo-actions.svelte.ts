import { commands, type RecordRef, type UndoResult } from '../ipc/bindings';
import { queryClient } from '../ipc/query-client';
import { unwrap } from '../ipc/unwrap';
import { notifyAction, notifyError } from '../ui/toast';
import { undoOutcome } from './undo';

const refresh = () => queryClient.invalidateQueries({ queryKey: ['activity'] });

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
      const outcome = undoOutcome(result, what);
      notifyAction(outcome.message, outcome.action.label, () => {
        if (outcome.action.kind === 'redo') void undoChange(result.new_record, what);
        else void useInstead(result.new_record, outcome.action.field, what);
      });
    }
    return result;
  } catch (failure) {
    notifyError(failure instanceof Error ? failure.message : 'Could not undo that.');
    return null;
  }
}

/** Keeps the later value an Undo replaced: an ordinary change. */
export async function useInstead(undo: RecordRef, field: string, what: string): Promise<void> {
  try {
    await unwrap(commands.activityUseInstead(undo, field));
    void refresh();
    notifyAction(`Kept your later change to “${what}”`, 'Undo', () => void undoChange(undo, what));
  } catch (failure) {
    notifyError(failure instanceof Error ? failure.message : 'Could not use that instead.');
  }
}
