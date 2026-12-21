import { walkStep } from '../../lib/list-focus';
import type { TimelineItem } from './timeline';

/** The lines of the list the keyboard can stand on: rows and bursts (not day headings or the explainer). */
const walkable = (item: TimelineItem): item is Extract<TimelineItem, { kind: 'row' | 'burst' }> =>
  item.kind === 'row' || item.kind === 'burst';

/** Where ↑ or ↓ goes from the row with key `from` (null: none yet): another row's key, or off an end. */
export type RowWalk = { key: string } | { edge: 'start' | 'end' };

export function walkRows(
  items: readonly TimelineItem[],
  from: string | null,
  dir: 'up' | 'down',
): RowWalk | null {
  const keys = items.filter(walkable).map((item) => item.key);
  const step = walkStep(keys.length, from === null ? -1 : keys.indexOf(from), dir);
  if (!step) return null;
  if ('edge' in step) return step;
  const key = keys[step.to];
  return key === undefined ? null : { key };
}

/** The row a bare page lands on: the newest. */
export const landingRow = (items: readonly TimelineItem[]): string | null =>
  items.find(walkable)?.key ?? null;
