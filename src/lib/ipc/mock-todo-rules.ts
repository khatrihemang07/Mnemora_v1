/** The rules the Todo mock shares across its commands: validation, Due dates and Repeats. */

import { addDays } from '../ui/calendar';
import {
  anchoredOn,
  firstMatch,
  type RepeatRule,
  ruleProblem,
  settleRule,
} from '../ui/when-repeat';
import type { AppError, LocalNow, Task, TodoList } from './bindings';

export const MAX_TITLE_CHARS = 500;
export const MAX_LIST_NAME_CHARS = 60;
export const MAX_EMOJI_CHARS = 16;
export const MAX_COMMENT_CHARS = 5000;

export const fail = (code: AppError['code'], message: string): AppError => ({
  code,
  message,
  details: null,
});
export const copy = <T>(v: T): T => JSON.parse(JSON.stringify(v));

/** Mirrors `validate_title`: returns the trimmed title or throws a validation error. */
export function validateTitle(title: string): string {
  const t = title.trim();
  if (!t) throw fail('validation', 'A Task needs a title');
  if (/[\n\r]/.test(t)) throw fail('validation', 'A title must be a single line');
  if ([...t].length > MAX_TITLE_CHARS) {
    throw fail('validation', 'A title can be at most 500 characters');
  }
  return t;
}

/** Mirrors `validate_body`: the trimmed Comment or a validation error. */
export function validateBody(body: string): string {
  const b = body.trim();
  if (!b) throw fail('validation', "A comment can't be blank");
  if ([...b].length > MAX_COMMENT_CHARS) {
    throw fail('validation', 'A comment can be at most 5000 characters');
  }
  return b;
}

/** Mirrors `validate_list_name`: returns the trimmed name or throws a validation error. */
export function validateListName(name: string): string {
  const n = name.trim();
  if (!n) throw fail('validation', 'A List needs a name');
  if (/[\n\r]/.test(n)) throw fail('validation', 'A List name must be a single line');
  if ([...n].length > MAX_LIST_NAME_CHARS) {
    throw fail('validation', 'A List name can be at most 60 characters');
  }
  return n;
}

/** Letters that do not decompose into a base letter plus a mark; mirrors `fold_char` in core. */
export const FOLD_EXTRA: Record<string, string> = { đ: 'd', ø: 'o', ł: 'l', ı: 'i' };

/** Mirrors `mnemora_core::text::fold`: lowercase with accents removed. */
export function foldName(name: string): string {
  return [...name.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase()]
    .map((c) => FOLD_EXTRA[c] ?? c)
    .join('');
}

/** Mirrors `validate_emoji`: a few characters with no letters or spaces; blank means none. */
export function validateEmoji(emoji: string | null): string | null {
  const e = emoji?.trim();
  if (!e) return null;
  if ([...e].length > MAX_EMOJI_CHARS || /[\s\p{Cc}A-Za-z]/u.test(e)) {
    throw fail('validation', "That doesn't look like an emoji");
  }
  return e;
}

export const DAY_MS = 86_400_000;

/** Mirrors `epoch_day`: days since 1970-01-01 of a real `YYYY-MM-DD` date, else null. */
export function epochDay(date: string): number | null {
  if (!/^\d{4}-\d{2}-\d{2}$/.test(date)) return null;
  const [y = 0, m = 0, d = 0] = date.split('-').map(Number);
  const at = new Date(Date.UTC(y, m - 1, d));
  at.setUTCFullYear(y); // years below 100 would otherwise mean 19xx
  const real = at.getUTCFullYear() === y && at.getUTCMonth() === m - 1 && at.getUTCDate() === d;
  return real && y >= 1 ? Math.round(at.getTime() / DAY_MS) : null;
}

/** Mirrors `is_time`: `HH:MM` on a 24-hour clock. */
export const isTime = (time: string): boolean => /^([01]\d|2[0-3]):[0-5]\d$/.test(time);

export const checkClock = (local: LocalNow) => {
  if (epochDay(local.today) === null) throw fail('validation', 'Not a valid date');
  if (!isTime(local.now)) throw fail('validation', 'Not a valid time');
};

/**
 * Mirrors `resolve_when`: the Due date and time a pick means. A date is taken as given (past
 * ones are refused); a time without a date means today if still ahead, otherwise tomorrow.
 */
export function resolveWhen(
  date: string | null,
  time: string | null,
  local: LocalNow,
): [string | null, string | null] {
  checkClock(local);
  if (time !== null && !isTime(time)) throw fail('validation', 'Not a valid time');
  if (date !== null) {
    if (epochDay(date) === null) throw fail('validation', 'Not a valid date');
    if (date < local.today) throw fail('validation', 'That date is in the past');
    return [date, time];
  }
  if (time === null) return [null, null];
  return [time >= local.now ? local.today : addDays(local.today, 1), time];
}

/** Mirrors `reset_checklist`: every ticked Checklist item unticked. */
export const resetChecklist = (notes: string): string =>
  notes.replace(/^([^\S\n]*[-*+] )\[[xX]\]/gm, '$1[ ]');

/** Mirrors `RepeatRule::check`: the rule settled for storage, or a validation error. */
export function checkRule(rule: RepeatRule): RepeatRule {
  const problem = ruleProblem(rule);
  if (problem) throw fail('validation', problem);
  return settleRule(rule);
}

/** Longest record of understood words, like `MAX_UNDERSTOOD_CHARS` in Rust. */
export const MAX_UNDERSTOOD_CHARS = 4000;

/** Mirrors `validate_understood`: a JSON array of at most 4000 characters, or nothing. */
export function validateUnderstood(understood: string | null | undefined): string | null {
  if (understood === null || understood === undefined) return null;
  let ok = [...understood].length <= MAX_UNDERSTOOD_CHARS;
  if (ok) {
    try {
      ok = Array.isArray(JSON.parse(understood));
    } catch {
      ok = false;
    }
  }
  if (!ok) throw fail('validation', 'That record of understood words is not valid');
  return understood;
}

/**
 * Mirrors `settle_when`: a time without a date means today if still ahead, otherwise tomorrow; a
 * Repeat without a date gives the first day it lands on; past dates are refused.
 */
export function settleWhen(
  date: string | null,
  time: string | null,
  repeat: RepeatRule | null,
  local: LocalNow,
): [string | null, string | null, RepeatRule | null] {
  const rule = repeat ? checkRule(repeat) : null;
  if (date === null && rule) {
    checkClock(local);
    if (time !== null && !isTime(time)) throw fail('validation', 'Not a valid time');
    return [firstMatch(rule, local.today), time, rule];
  }
  const [d, t] = resolveWhen(date, time, local);
  return [d, t, rule];
}

/** A month or year rule that already keeps to a day of the month. */
export const hasDay = (r: RepeatRule) =>
  (r.freq === 'month' || r.freq === 'year') && (r.days ?? 0) !== 0;

/** The Task's Repeat, or none. */
export function ruleOf(t: Task): RepeatRule | null {
  if (t.repeat_freq === null || t.repeat_every === null || t.repeat_mode === null) return null;
  return {
    freq: t.repeat_freq,
    every: t.repeat_every,
    days: t.repeat_days,
    mode: t.repeat_mode,
  };
}

/**
 * Mirrors `assign_when`: puts a When and Repeat on a Task and says whether anything changed. No
 * date means no time and no Repeat; a new date is the new anchor of a month or year Repeat unless
 * `keepDay` and the rule has a day already.
 */
export function assignWhen(
  task: Task,
  date: string | null,
  time: string | null,
  rule: RepeatRule | null,
  keepDay: boolean,
): boolean {
  let next = rule;
  if (date === null) next = null;
  else if (next && !(keepDay && hasDay(next))) next = anchoredOn(next, date);
  const before = ruleOf(task);
  if (
    task.due_date === date &&
    task.due_time === time &&
    JSON.stringify(before) === JSON.stringify(next)
  ) {
    return false;
  }
  task.due_date = date;
  task.due_time = time;
  task.repeat_freq = next?.freq ?? null;
  task.repeat_every = next?.every ?? null;
  task.repeat_days = next?.days ?? null;
  task.repeat_mode = next?.mode ?? null;
  return true;
}

/**
 * Mirrors `in_day`: timed Tasks first by time; inside one time block the more urgent Priority
 * goes first; ties keep the manual order.
 */
export function inDay(a: Task, b: Task): number {
  if (a.due_time !== null && b.due_time !== null && a.due_time !== b.due_time) {
    return a.due_time < b.due_time ? -1 : 1;
  }
  if ((a.due_time === null) !== (b.due_time === null)) return a.due_time === null ? 1 : -1;
  if (a.priority !== b.priority) return a.priority - b.priority;
  return byKey(a, b);
}
export const byDateThenDay = (a: Task, b: Task) =>
  a.due_date === b.due_date ? inDay(a, b) : (a.due_date ?? '') < (b.due_date ?? '') ? -1 : 1;

/** Plain byte-order comparison of keys (what SQLite's default collation does). */
export const byKey = (a: Task, b: Task) =>
  a.sort_key < b.sort_key ? -1 : a.sort_key > b.sort_key ? 1 : a.id < b.id ? -1 : 1;
export const byListKey = (a: TodoList, b: TodoList) =>
  a.sort_key < b.sort_key ? -1 : a.sort_key > b.sort_key ? 1 : a.id < b.id ? -1 : 1;
