// The Todo widget's Task sheet is native and gets its words from Rust ports of these rules; the
// same cases run in crates/todo/src/sheet_fixture_tests.rs.
import { describe, expect, it } from 'vitest';
import fixture from '../../lib/ipc/fixtures/task-sheet.json';
import { markPieces } from '../../lib/ui/mark-words';
import type { Inline } from '../../lib/ui/markdown/ast';
import { parseInlineMarkdown } from '../../lib/ui/markdown/inline';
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
import { completedMessage, deletedMessage, wontMessage } from './tasks';
import { understoodMarks } from './understood';

process.env.TZ = fixture.zone;

type Fields = Parameters<typeof understoodMarks>[0];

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
    expect(movedMessage(c.list === null ? null : ({ name: c.list } as never))).toBe(c.moved);
  });

  it.each(fixture.unchanged_ranges)('unchanged words of $old in $new', (c) => {
    expect(unchangedRanges(c.old, c.new).map((r) => [r.start, r.end])).toEqual(c.ranges);
  });

  it.each(fixture.toggle)('ticking line $line of $notes', (c) => {
    expect(toggleTaskLine(c.notes, c.line)).toBe(c.out);
  });

  it.each(fixture.marks)('$name', (c) => {
    const lists = c.lists as Record<string, string>;
    const marks = understoodMarks({ understood: c.understood, ...c.fields } as Fields, {
      today: c.today,
      timeFormat: c.format as '12h' | '24h',
      listName: (id) => lists[id] ?? null,
    });
    const nodes = parseInlineMarkdown(c.title);
    const texts: string[] = [];
    const collect = (list: Inline[]) => {
      for (const n of list) {
        if (n.t === 'text') texts.push(n.s);
        else if ('c' in n) collect(n.c);
      }
    };
    collect(nodes);
    const cut = markPieces(texts, marks);
    let at = 0;
    const apply = (list: Inline[]): unknown[] =>
      list.flatMap((n): unknown[] => {
        if (n.t === 'text') {
          return (cut[at++] ?? []).map((p) =>
            p.title ? { t: 'text', s: p.text, note: p.title } : { t: 'text', s: p.text },
          );
        }
        return 'c' in n ? [{ ...n, c: apply(n.c) }] : [n];
      });
    expect(apply(nodes)).toEqual(c.spans);
  });
});
