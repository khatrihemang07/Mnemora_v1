import { describe, expect, it } from 'vitest';
import { whenFromParse } from '../../modules/todo/when-typed';
import {
  datesBetween,
  phoneRepeatPresets,
  presetKey,
  type RepeatRule,
  shortRepeatLabel,
} from '../ui/when-repeat';
import { endlessMonths, infoLine, openWeekIndex, phoneQuickRows, pickText } from '../ui/when-sheet';
import { timeSuggestions } from '../ui/when-time';
import type { ParseRequest } from './bindings';
import fixture from './fixtures/when-sheet.json';
import { foldName } from './mock-todo';
import { parseText } from './mock-todo-parse';

// The Todo widget's copy of the Date sheet (crates/todo/src/when_sheet_rules.rs) runs the same cases.

type WeekStart = 'mon' | 'sun';

describe('when-sheet fixture, against the app', () => {
  it.each(fixture.quick_rows)('quick rows: $name', (c) => {
    const rows = phoneQuickRows({
      today: c.today,
      weekStart: c.week_start as WeekStart,
      picked: c.picked,
      hadDate: c.had_date,
      allowClear: true,
    });
    expect(rows.map((r) => [r.key, r.label, r.date, r.hint])).toEqual(c.rows);
  });

  it.each(fixture.months)('months: $name', (c) => {
    expect(endlessMonths(c.today, c.week_start as WeekStart, c.count)).toEqual(c.months);
  });

  it.each(fixture.info_line)('info line: $text', ({ date, today, count, text }) => {
    expect(infoLine(date, today, count)).toBe(text);
  });

  it.each(fixture.pick_text)('field text: $text', ({ date, time, repeat, today, format, text }) => {
    expect(pickText({ date, time, repeat }, today, format as '24h' | '12h')).toBe(text);
  });

  it.each(fixture.repeat_menu)('repeat menu: $name', ({ date, current, options }) => {
    // The menu's ticking, as WhenRepeatMenu does it.
    const rule = current as RepeatRule;
    const ticked = rule.mode === 'after' ? null : presetKey(rule);
    const got = phoneRepeatPresets(date).map((p) => [
      p.key,
      p.label,
      p.rule.freq,
      p.rule.days,
      p.key === ticked,
    ]);
    expect(got).toEqual(options);
  });

  it.each(fixture.short_repeat_label)('repeat chip: $label', ({ repeat, date, label }) => {
    expect(shortRepeatLabel(repeat as RepeatRule, date)).toBe(label);
  });

  it.each(fixture.rings)('rings: $name', ({ repeat, from, start, to, dates }) => {
    expect(datesBetween(repeat as RepeatRule, from, start, to)).toEqual(dates);
  });

  it.each(fixture.open_week)('opening week: $name', ({ today, rings, index }) => {
    const weeks = endlessMonths(today, 'mon', 3)
      .flatMap((m) => m.weeks)
      .map((w) => w.filter((d): d is string => d !== null));
    expect(openWeekIndex(weeks, rings)).toBe(index);
  });

  it.each(fixture.time_suggestions)('typed time: "$text"', ({ text, times }) => {
    expect(timeSuggestions(text)).toEqual(times);
  });

  it.each(fixture.typed)('typed date: "$text"', ({ text, expect: want }) => {
    const request: ParseRequest = {
      text,
      ignored: [],
      prefer: {},
      frozen: [],
      today: '2026-12-09',
      now: '14:05',
      week_start: 'mon',
    };
    expect(whenFromParse(text, parseText(request, [], foldName))).toEqual(want);
  });
});
