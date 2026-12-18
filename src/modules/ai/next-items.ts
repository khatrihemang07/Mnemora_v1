import type { NextItem, NextKind } from '../../lib/ipc/bindings';

/** The order Next shows its kinds in: what the person meant, what slips, what is due, then the rest. */
export const NEXT_ORDER: readonly NextKind[] = [
  'intention',
  'slipping',
  'due',
  'thread',
  'wellbeing',
  'question',
  'win',
];

/** The words over each group of Next items. */
export const NEXT_LABEL: Record<NextKind, string> = {
  intention: 'You meant to',
  slipping: 'Slipping',
  due: 'Due',
  thread: 'Worth following up',
  wellbeing: 'How you are',
  question: 'To think about',
  win: 'Keep it going',
};

/** How many items Home's Next card shows. */
export const HOME_NEXT_LIMIT = 5;

export interface NextGroup {
  kind: NextKind;
  label: string;
  items: NextItem[];
}

/**
 * Next items grouped by kind in `NEXT_ORDER`, the Reflection's own order kept inside a kind. At most
 * `limit` items are kept, counted in that order (so what is cut is the least pressing).
 */
export function groupNext(
  items: readonly NextItem[],
  limit = Number.POSITIVE_INFINITY,
): NextGroup[] {
  const groups: NextGroup[] = [];
  let left = limit;
  for (const kind of NEXT_ORDER) {
    const own = items.filter((item) => item.kind === kind).slice(0, Math.max(left, 0));
    if (own.length === 0) continue;
    left -= own.length;
    groups.push({ kind, label: NEXT_LABEL[kind], items: own });
  }
  return groups;
}

/**
 * The link a Next item opens: its Task, or its Entry on the Page `entryDate`. An Entry whose Page is
 * not known opens the Journal; an item that is about neither opens nothing.
 */
export function nextLink(item: NextItem, entryDate: string | null): string | null {
  if (!item.source_id) return null;
  if (item.source_module === 'todo')
    return `mnemora://todo?task=${encodeURIComponent(item.source_id)}`;
  if (item.source_module === 'journal') {
    return entryDate
      ? `mnemora://journal?date=${entryDate}&entry=${encodeURIComponent(item.source_id)}`
      : 'mnemora://journal';
  }
  return null;
}

/** The keys to try for focus once the item `key` is dismissed: the row after it, then the one before. */
export function focusAfterDismiss(keys: readonly string[], key: string): string[] {
  const at = keys.indexOf(key);
  if (at < 0) return [];
  return [keys[at + 1], keys[at - 1]].filter((k): k is string => !!k);
}
