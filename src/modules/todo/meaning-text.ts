import type { RepeatRule } from '../../lib/ipc/bindings';
import type { TimeFormat } from '../../lib/time/format';
import { dayText } from '../../lib/ui/when-grid';
import { repeatLabel } from '../../lib/ui/when-repeat';
import { formatHm } from '../../lib/ui/when-time';

/**
 * Words for what the parser reads: a kind and a value (a date `YYYY-MM-DD`, a time `HH:MM`, the
 * Repeat as JSON, a Priority number, a List's id) said in the user's terms. The native widget's
 * Task sheet still says its values this way (`widget-text.json`).
 */
export type WordKind = 'date' | 'time' | 'repeat' | 'prio' | 'list';

/** A Repeat read back from its JSON, or none. */
export function parseRepeat(value: string): RepeatRule | null {
  try {
    const r: unknown = JSON.parse(value);
    if (typeof r !== 'object' || r === null) return null;
    const { freq, every, days, mode } = r as Record<string, unknown>;
    if (typeof freq !== 'string' || typeof every !== 'number' || typeof mode !== 'string') {
      return null;
    }
    return { freq, every, days: typeof days === 'number' ? days : null, mode };
  } catch {
    return null;
  }
}

/** What the meaning of a word needs to be shown in the user's terms. */
export interface MeaningContext {
  today: string;
  timeFormat: TimeFormat;
  /** A List's name from its id, or none when it is gone. */
  listName: (id: string) => string | null;
}

/** A value as words: `Fri 23 Oct`, `9:30 PM`, `Every 2 weeks`, `P1`, a List's name. */
export function meaningText(kind: WordKind, value: string, cx: MeaningContext): string {
  switch (kind) {
    case 'date':
      return dayText(value, cx.today);
    case 'time':
      return formatHm(value, cx.timeFormat);
    case 'prio':
      return `P${value}`;
    case 'repeat': {
      const rule = parseRepeat(value);
      return rule ? repeatLabel(rule) : value;
    }
    case 'list':
      return cx.listName(value) ?? 'a List that is gone';
  }
}
