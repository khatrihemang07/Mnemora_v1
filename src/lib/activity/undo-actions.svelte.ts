import { SvelteMap } from 'svelte/reactivity';
import { type Clash, commands, type RecordRef, type UndoResult } from '../ipc/bindings';
import { queryClient } from '../ipc/query-client';
import { unwrap } from '../ipc/unwrap';
import { notifyAction, notifyError } from '../ui/toast';
import { recordKey, undoOutcome } from './undo';

/** Clashes an Undo reported this session, by the Undo's record: its Activity row keeps "Use ‹value› instead". */
const clashes = new SvelteMap<string, Clash[]>();

/** The clashes remembered for an Undo row, if any. */
export const clashesOf = (undo: RecordRef): Clash[] => clashes.get(recordKey(undo)) ?? [];

const remember = (result: UndoResult) => {
  if (result.clashes.length > 0) clashes.set(recordKey(result.new_record), result.clashes);
};
const forget = (undo: RecordRef) => void clashes.delete(recordKey(undo));

const refresh = () => queryClient.invalidateQueries({ queryKey: ['activity'] });

/** Undoes a change and tells the person what happened, with Redo or "Use ‹value› instead". */
export async function undoChange(
  record: RecordRef,
  what: string,
  options: { quiet?: boolean; onresult?: (result: UndoResult) => void } = {},
): Promise<UndoResult | null> {
  try {
    const result = await unwrap(commands.activityUndo(record));
    remember(result);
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
    forget(undo);
    void refresh();
    notifyAction(`Kept your later change to “${what}”`, 'Undo', () => void undoChange(undo, what));
  } catch (failure) {
    notifyError(failure instanceof Error ? failure.message : 'Could not use that instead.');
  }
}
