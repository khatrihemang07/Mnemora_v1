import type { ReflectionKind } from '../../lib/ipc/bindings';
import { carryPeriod, isFinished, ownerMonth, periodEnd, periodStartOf } from './reflection-period';

let remembered: string | null = null;

/** The last Day the person looked at in this session, or none. */
export const anchorDay = (): string | null => remembered;

/** Remembers the Day on screen: a switch of kind keeps near it. */
export function rememberDay(day: string): void {
  remembered = day;
}

/** What a switch of kind knows about where the person has been and what there is to read. */
export interface Landing {
  weekStart: 'mon' | 'sun';
  /** The last Day the person looked at (kept for the session), if any. */
  anchor: string | null;
  /** Days with something to read, as far as the dates query has them (at least the period's own). */
  days: readonly string[];
  /** Days that have a Reflection. */
  keptDays: readonly string[];
  today: string;
  hour: number;
}

const SIZE: Record<ReflectionKind, number> = { day: 0, week: 1, month: 2 };

/**
 * The first day of the period of kind `to` that a switch from the period of kind `from` starting on
 * `start` lands on, so switching kind keeps the person near the Day they were looking at.
 *
 * To a smaller kind: the anchor Day when it lies inside the period (a Week: the one holding it),
 * else the latest finished Day of the period with records or a Reflection, else the period's start
 * (`carryPeriod`). To a larger kind: the period holding the anchor Day when it lies inside the one
 * left (a Day's Week or Month), and from a Week always its owner Month (`carryPeriod`), even when the anchor Day lies in the other month.
 */
export function landOn(
  from: ReflectionKind,
  start: string,
  to: ReflectionKind,
  ctx: Landing,
): string {
  if (from === to) return start;
  const end = periodEnd(from, start);
  const anchor = from === 'day' ? start : ctx.anchor;
  const inside = anchor !== null && anchor >= start && anchor <= end ? anchor : null;
  if (SIZE[to] > SIZE[from]) {
    // A Week always goes to its owner Month, so Month, Week, Month is stable.
    return inside === null || from === 'week'
      ? carryPeriod(from, start, to, ctx.weekStart)
      : periodStartOf(to, inside, ctx.weekStart);
  }
  // A Month reached from the Week holding the anchor Day (which that Month owns, though the Day may
  // lie in the neighbouring month) goes back to that Week.
  if (from === 'month' && to === 'week' && inside === null && anchor !== null) {
    const held = periodStartOf('week', anchor, ctx.weekStart);
    if (ownerMonth(held) === start) return held;
  }
  const day = inside ?? latestWithRecords(start, end, ctx);
  if (day === null) return carryPeriod(from, start, to, ctx.weekStart);
  return periodStartOf(to, day, ctx.weekStart);
}

/** The latest finished Day in `start`..`end` that has records or a Reflection. */
function latestWithRecords(start: string, end: string, ctx: Landing): string | null {
  let best: string | null = null;
  for (const day of [...ctx.days, ...ctx.keptDays]) {
    if (day < start || day > end || (best !== null && day <= best)) continue;
    if (isFinished('day', day, ctx.today, ctx.hour)) best = day;
  }
  return best;
}
