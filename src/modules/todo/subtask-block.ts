// The pure parts of the desktop Task modal's Sub-tasks block: the progress ring, Hide completed.

/** How many Tasks' Hide completed choice is remembered; the oldest are forgotten past this. */
export const HIDDEN_LIMIT = 500;

/** The progress ring's arc: `filled` of `circumference` is drawn in the accent, the rest is the track. */
export function progressRing(
  done: number,
  total: number,
  radius: number,
): { circumference: number; filled: number; fraction: number } {
  const circumference = 2 * Math.PI * radius;
  const fraction = total <= 0 ? 0 : Math.min(1, Math.max(0, done / total));
  return { circumference, filled: circumference * fraction, fraction };
}

/** The rows to draw: with completed ones hidden, only open rows (and `keepId`, which is open in the modal). */
export function visibleSubtasks<T extends { id: string; state: string }>(
  rows: readonly T[],
  hideCompleted: boolean,
  keepId: string | null = null,
): T[] {
  return hideCompleted ? rows.filter((r) => r.state === 'open' || r.id === keepId) : [...rows];
}

/** The text button's label: what pressing it does. */
export const hideCompletedLabel = (hidden: boolean): string =>
  hidden ? 'Show completed' : 'Hide completed';

/** The Tasks whose completed Sub-tasks are hidden, from what was stored (anything odd is none). */
export function parseHiddenIds(raw: string | null): string[] {
  if (!raw) return [];
  try {
    const parsed: unknown = JSON.parse(raw);
    return Array.isArray(parsed) ? parsed.filter((v): v is string => typeof v === 'string') : [];
  } catch {
    return [];
  }
}

/** The list with `id` in it (`hidden`) or out of it; the oldest go past the limit. */
export function toggleHidden(ids: readonly string[], id: string, hidden: boolean): string[] {
  const rest = ids.filter((x) => x !== id);
  if (!hidden) return rest;
  // Already hidden: keep its place.
  if (ids.includes(id)) return [...ids];
  return [...rest, id].slice(-HIDDEN_LIMIT);
}
