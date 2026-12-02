/** What a press of Enter does in the editor. */
export type EnterAction = 'pick' | 'finish' | 'newline';

/**
 * Enter and Shift+Enter. An open slash menu takes either first. Otherwise Enter finishes when the
 * editor has a finish action to offer (`enterFinishes`: not on a phone, where Return is a new
 * line), and Shift+Enter is always the list-aware new line.
 */
export function enterAction(
  shift: boolean,
  slashOpen: boolean,
  enterFinishes: boolean,
): EnterAction {
  if (slashOpen) return 'pick';
  return !shift && enterFinishes ? 'finish' : 'newline';
}
