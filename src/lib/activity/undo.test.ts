import { describe, expect, it } from 'vitest';
import type { ActivityRowView, UndoResult } from '../ipc/bindings';
import {
  changeText,
  fieldName,
  recordKey,
  redidText,
  sourceMark,
  undidText,
  undoneRecords,
  undoOutcome,
  undoSubject,
} from './undo';

const result = (over: Partial<UndoResult> = {}): UndoResult => ({
  summary: 'Undid it',
  clashes: [],
  had_later_edits: false,
  new_record: { device: 'd', seq: 9 },
  ...over,
});

describe('fieldName', () => {
  it('names known keys and spaces out the rest', () => {
    expect(fieldName('due_date')).toBe('Due date');
    expect(fieldName('priority')).toBe('Priority');
    expect(fieldName('some_new_key')).toBe('Some new key');
  });
});

describe('undoOutcome', () => {
  it('names the item and writes a day the way the app does', () => {
    const out = undoOutcome(
      result({ clashes: [{ field: 'due_date', replaced: '2026-12-23', put_back: '2026-12-18' }] }),
      'Call dentist',
      '12h',
    );
    expect(out.message).toBe('Undid “Call dentist” · your later Due date Wed 23 Dec replaced');
  });

  it('words ⌘Z and ⌘⇧Z like the Undo button', () => {
    expect(undidText('Moved to Mon')).toBe(undoOutcome(result(), 'Moved to Mon', '12h').message);
    expect(redidText('Moved to Mon')).toBe('Redid “Moved to Mon”');
    expect(undidText('x'.repeat(60))).toBe(`Undid “${'x'.repeat(39)}…”`);
  });

  it('says Undid with Redo', () => {
    expect(undoOutcome(result(), 'Moved to Mon', '12h')).toEqual({
      message: 'Undid “Moved to Mon”',
      action: { label: 'Redo', kind: 'redo' },
    });
  });

  it('says what a clash replaced and offers to keep it', () => {
    const out = undoOutcome(
      result({ clashes: [{ field: 'due_date', replaced: 'Wed', put_back: 'Mon' }] }),
      'Moved',
      '12h',
    );
    expect(out.message).toBe('Undid “Moved” · your later Due date Wed replaced');
    expect(out.action).toEqual({
      label: 'Use mine instead',
      kind: 'useInstead',
      fields: ['due_date'],
    });
  });

  it('lists every clash compactly and keeps all of them with one button', () => {
    const out = undoOutcome(
      result({
        clashes: [
          { field: 'due_date', replaced: 'Wed', put_back: 'Mon' },
          { field: 'priority', replaced: 'High', put_back: 'Low' },
        ],
      }),
      'x',
      '12h',
    );
    expect(out.message).toBe('Undid “x” · your later Due date Wed, Priority High replaced');
    expect(out.action).toEqual({
      label: 'Use mine instead',
      kind: 'useInstead',
      fields: ['due_date', 'priority'],
    });
  });

  it('says a created item with later edits was removed, with Undo', () => {
    expect(undoOutcome(result({ had_later_edits: true }), 'Call dentist', '12h')).toEqual({
      message: 'Removed “Call dentist” (had later edits)',
      action: { label: 'Undo', kind: 'redo' },
    });
  });
});

describe('sourceMark', () => {
  const mark = (source: ActivityRowView['source'], origin: string | null) =>
    sourceMark({ source, origin }, '24h');

  it('names a So far’s time as the Time format says', () => {
    const so = { source: 'ai' as const, origin: 'sofar/day/2026-12-16@14:05' };
    expect(sourceMark(so, '12h')?.text).toBe('by AI · So far · Wed 16 Dec · 2:05 PM');
    expect(sourceMark(so, '24h')?.text).toBe('by AI · So far · Wed 16 Dec · 14:05');
  });

  it('links a Run to its Conversation', () => {
    expect(mark('ai', 'run/c1/q1')).toEqual({
      text: 'by AI',
      link: { kind: 'conversation', path: '/ai?conversation=c1' },
    });
  });

  it('links a Reflection to its page', () => {
    expect(mark('ai', 'reflection/day/2026-12-16')?.link).toEqual({
      kind: 'reflection',
      path: '/ai/reflections?kind=day&date=2026-12-16',
    });
  });

  it('writes a So far origin as plain text', () => {
    const m = mark('ai', 'sofar/day/2026-12-16@14:05');
    expect(m?.link).toEqual({ kind: 'text' });
    expect(m?.text).toBe('by AI · So far · Wed 16 Dec · 14:05');
    expect(mark('ai', 'sofar/week/2026-12-14@09:30')?.text).toBe(
      'by AI · So far · week of 14 Dec · 09:30',
    );
    expect(mark('ai', 'sofar/month/2026-12-01@09:30')?.text).toBe(
      'by AI · So far · December · 09:30',
    );
    expect(mark('ai', 'sofar/day/2026-12-16')?.text).toBe('by AI · So far · Wed 16 Dec');
  });

  it('marks Next, and leaves other rows alone', () => {
    expect(mark('next', null)?.text).toBe('from Next');
    expect(mark('widget', null)).toBeNull();
    expect(mark(null, null)).toBeNull();
    expect(mark('ai', null)?.link).toEqual({ kind: 'text' });
  });
});

describe('rows', () => {
  it('joins label and detail', () => {
    expect(changeText({ label: 'Moved', detail: 'to Mon' })).toBe('Moved to Mon');
    expect(changeText({ label: 'Done', detail: '' })).toBe('Done');
  });

  it('finds the changes that were undone', () => {
    const set = undoneRecords([{ undoes: { device: 'd', seq: 3 } }, { undoes: null }]);
    expect(set.has(recordKey({ device: 'd', seq: 3 }))).toBe(true);
    expect(set.size).toBe(1);
  });
});

describe('undoSubject', () => {
  it('names the item by its title, else by the change', () => {
    expect(undoSubject({ label: 'Created', detail: 'in Errands', title: 'Buy milk' })).toBe(
      'Buy milk',
    );
    expect(undoSubject({ label: 'Created', detail: 'in Errands', title: ' ' })).toBe(
      'Created in Errands',
    );
  });
});

describe('a time a later change had set', () => {
  const clash = { field: 'due_time', replaced: '14:00', put_back: '09:00' };

  it('is named as the Time format says', () => {
    expect(undoOutcome(result({ clashes: [clash] }), 'Call', '12h').message).toBe(
      'Undid “Call” · your later Due time 2:00 PM replaced',
    );
    expect(undoOutcome(result({ clashes: [clash] }), 'Call', '24h').message).toBe(
      'Undid “Call” · your later Due time 14:00 replaced',
    );
  });
});
