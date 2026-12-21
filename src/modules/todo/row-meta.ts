/** Small pure rules of the Task row and the add row; no DOM. */

/** One part of a row's meta line. */
export type MetaPart =
  | 'date'
  | 'time'
  | 'repeat'
  | 'closed'
  | 'occurrence'
  | 'children'
  | 'steps'
  | 'comments';

const PHONE_ORDER: readonly MetaPart[] = [
  'date',
  'time',
  'repeat',
  'closed',
  'occurrence',
  'children',
  'steps',
  'comments',
];

// Desktop copies the reference: date, ⤷ n/m Sub-tasks, 💬 count, then our own extras.
const DESKTOP_ORDER: readonly MetaPart[] = [
  'date',
  'closed',
  'occurrence',
  'children',
  'comments',
  'time',
  'repeat',
  'steps',
];

/** The order the meta line draws its parts in. The phone's stays as it was. */
export const metaOrder = (phone: boolean): readonly MetaPart[] =>
  phone ? PHONE_ORDER : DESKTOP_ORDER;

/** The words of an add row: desktop says "Add task" where the phone says "New task". */
export const addRowLabel = (label: string, phone: boolean): string =>
  !phone && label === 'New task' ? 'Add task' : label;
