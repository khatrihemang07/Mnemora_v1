/**
 * What made an AI change, as the change log keeps it after `ai:` or `next:` in a record's source
 * (`run/<conversation>/<run>`, `reflection/<period>/<start>`, `sofar/<period>/<start>@<HH:MM>`).
 * The one place the string is written and read, as Rust's `Origin` is (crates/ai/src/origin.rs).
 */
import type { Origin, ReflectionKind } from './ipc/bindings';

const PERIODS: readonly string[] = ['day', 'week', 'month'];
const DAY = /^\d{4}-\d{2}-\d{2}$/;
const TIME = /^([01]\d|2[0-3]):[0-5]\d$/;

const isPeriod = (word: string | undefined): word is ReflectionKind =>
  word !== undefined && PERIODS.includes(word);

/** The origin as stored. */
export function formatOrigin(origin: Origin): string {
  switch (origin.type) {
    case 'run':
      return `run/${origin.conversation}/${origin.run}`;
    case 'reflection':
      return `reflection/${origin.period}/${origin.start}`;
    case 'so_far':
      return `sofar/${origin.period}/${origin.start}${origin.at ? `@${origin.at}` : ''}`;
  }
}

/** Reads a stored origin; null when it is not one Rust writes. A So far's time may follow a slash (an older build). */
export function parseOrigin(text: string | null | undefined): Origin | null {
  const [head, ...rest] = (text ?? '').split('/');
  if (head === 'run') {
    const [conversation, run] = rest;
    return conversation && run && rest.length === 2 ? { type: 'run', conversation, run } : null;
  }
  const [period, tail, later] = rest;
  if (!isPeriod(period) || !tail) return null;
  if (head === 'reflection') {
    return DAY.test(tail) && rest.length === 2 ? { type: 'reflection', period, start: tail } : null;
  }
  if (head === 'sofar') {
    const [start, at] = tail.split('@');
    const time = at ?? later;
    if (!start || !DAY.test(start)) return null;
    return { type: 'so_far', period, start, at: time && TIME.test(time) ? time : null };
  }
  return null;
}

/** A kept Reflection's origin. */
export const reflectionOrigin = (period: ReflectionKind, start: string): Origin => ({
  type: 'reflection',
  period,
  start,
});

/** A So far's origin: the period and the time it was written as of (`HH:MM`). */
export const soFarOrigin = (period: ReflectionKind, start: string, at: string): Origin => ({
  type: 'so_far',
  period,
  start,
  at,
});
