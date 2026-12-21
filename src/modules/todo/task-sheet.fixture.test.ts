// The Todo widget's Task sheet is native and gets its words from Rust ports of these rules; the
// same cases run in crates/todo/src/sheet_fixture_tests.rs.
import { describe, expect, it } from 'vitest';
import fixture from '../../lib/ipc/fixtures/task-sheet.json';
import { toggleTaskLine } from '../../lib/ui/markdown/tasks';
import { unchangedRanges } from './capture';
import {
  commentStamp,
  completedRepeatMessage,
  createdStamp,
  skippedMessage,
  stampLabel,
} from './dates';
import { movedMessage } from './lists';
import {
  cascadeMessage,
  completedMessage,
  deletedMessage,
  reopenedTooMessage,
  wontMessage,
} from './tasks';

process.env.TZ = fixture.zone;

describe('task sheet fixture', () => {
  it.each(fixture.stamps)('stamps at $today', (c) => {
    const format = c.format as '12h' | '24h';
    expect(stampLabel(c.at, c.today, format)).toBe(c.stamp);
    expect(stampLabel(c.at, c.today, format, false)).toBe(c.day);
    expect(commentStamp(c.at, c.today, format)).toBe(c.comment);
    expect(createdStamp(c.at, c.today, format)).toBe(c.created);
  });

  it.each(fixture.toasts)('toasts for $title', (c) => {
    expect(completedMessage(c.title)).toBe(c.completed);
    expect(completedRepeatMessage(c.title, c.next, c.today)).toBe(c.completed_repeat);
    expect(skippedMessage(c.title, c.next, c.today)).toBe(c.skipped);
    expect(wontMessage(c.title)).toBe(c.wont);
    expect(deletedMessage(c.title)).toBe(c.deleted);
    expect(cascadeMessage('Completed', c.title, 3)).toBe(c.cascade_completed);
    expect(cascadeMessage('Won’t do', c.title, 1)).toBe(c.cascade_wont);
    expect(deletedMessage(c.title, 4)).toBe(c.deleted_with);
    expect(reopenedTooMessage(['Parent'])).toBe(c.reopened_too);
    expect(reopenedTooMessage(['Parent', 'A', 'B'])).toBe(c.reopened_above);
    expect(movedMessage(c.list === null ? null : ({ name: c.list } as never))).toBe(c.moved);
  });

  it.each(fixture.unchanged_ranges)('unchanged words of $old in $new', (c) => {
    expect(unchangedRanges(c.old, c.new).map((r) => [r.start, r.end])).toEqual(c.ranges);
  });

  it.each(fixture.toggle)('ticking line $line of $notes', (c) => {
    expect(toggleTaskLine(c.notes, c.line)).toBe(c.out);
  });
});
