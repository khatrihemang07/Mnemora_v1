import { describe, expect, it } from 'vitest';
import type { ChangeMade } from '../../lib/ipc/bindings';
import { changeLine, changesHeading, undoAllOrder } from './changes';

const change = (over: Partial<ChangeMade> = {}): ChangeMade => ({
  module: 'todo',
  entity: 'todo_task',
  id: 't1',
  verb: 'created',
  title: 'Call dentist',
  detail: 'Tomorrow',
  record: { device: 'd', seq: 1 },
  ...over,
});

describe('changeLine', () => {
  it('reads verb, thing, title and detail', () => {
    expect(changeLine(change())).toBe('Created Task “Call dentist” · Tomorrow');
    expect(changeLine(change({ entity: 'journal_entry', verb: 'appended', detail: null }))).toBe(
      'Added to Entry “Call dentist”',
    );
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
