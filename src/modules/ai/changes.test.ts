import { describe, expect, it } from 'vitest';
import type { ChangeMade } from '../../lib/ipc/bindings';
import { changeLine, changeLink, changesHeading, undoAllOrder } from './changes';

const change = (over: Partial<ChangeMade> = {}): ChangeMade => ({
  module: 'todo',
  entity: 'todo_task',
  id: 't1',
  verb: 'created',
  title: 'Call dentist',
  detail: 'Tomorrow',
  date: null,
  record: { device: 'd', seq: 1 },
  ...over,
});

describe('changeLine', () => {
  it('names a day and a time in the detail the way the app does', () => {
    const due = change({ verb: 'rescheduled', detail: 'Due 2026-12-23 21:30' });
    expect(changeLine(due, '12h')).toBe('Rescheduled Task “Call dentist” · Due Wed 23 Dec 9:30 PM');
    expect(changeLine(due, '24h')).toBe('Rescheduled Task “Call dentist” · Due Wed 23 Dec 21:30');
  });

  it('reads verb, thing, title and detail', () => {
    expect(changeLine(change(), '12h')).toBe('Created Task “Call dentist” · Tomorrow');
    expect(
      changeLine(change({ entity: 'journal_entry', verb: 'appended', detail: null }), '12h'),
    ).toBe('Added to Entry “Call dentist”');
  });
});

describe('changesHeading', () => {
  it('counts', () => {
    expect(changesHeading(1)).toBe('Changed 1 thing');
    expect(changesHeading(3)).toBe('Changed 3 things');
  });
});

describe('undoAllOrder', () => {
  it('goes newest first and skips what is undone or has no record', () => {
    const a = change({ record: { device: 'd', seq: 1 } });
    const b = change({ record: { device: 'd', seq: 2 } });
    const c = change({ record: { device: 'd', seq: 3 } });
    const none = change({ record: null });
    const order = undoAllOrder([a, b, c, none], new Set(['d/2']));
    expect(order.map((x) => x.record?.seq)).toEqual([3, 1]);
  });
});

describe('changeLink', () => {
  it('opens a Task by id and an Entry on its Page', () => {
    expect(changeLink(change())).toBe('mnemora://todo?view=all&task=t1');
    expect(changeLink(change({ module: 'journal', id: 'e 1', date: '2026-12-16' }))).toBe(
      'mnemora://journal?date=2026-12-16&entry=e%201',
    );
  });

  it('falls back to the id alone for a change kept without its date', () => {
    expect(changeLink(change({ module: 'journal', id: 'e1' }))).toBe('mnemora://journal?entry=e1');
  });
});
