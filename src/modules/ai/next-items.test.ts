import { describe, expect, it } from 'vitest';
import type { NextItem } from '../../lib/ipc/bindings';
import { focusAfterDismiss, groupNext, NEXT_LABEL, nextLink } from './next-items';

const item = (kind: NextItem['kind'], line: string, extra: Partial<NextItem> = {}): NextItem => ({
  key: `${kind}:${line}`,
  kind,
  line,
  ...extra,
});

describe('grouping Next', () => {
  it('orders Intention, Slipping, Due, then the rest, keeping the Reflection’s order inside a kind', () => {
    const groups = groupNext([
      item('win', 'w'),
      item('due', 'd1'),
      item('question', 'q'),
      item('intention', 'i1'),
      item('thread', 't'),
      item('slipping', 's'),
      item('wellbeing', 'b'),
      item('intention', 'i2'),
    ]);
    expect(groups.map((g) => g.kind)).toEqual([
      'intention',
      'slipping',
      'due',
      'thread',
      'wellbeing',
      'question',
      'win',
    ]);
    expect(groups[0]?.items.map((i) => i.line)).toEqual(['i1', 'i2']);
  });

  it('keeps five items, cutting from the end of that order', () => {
    const many = [
      item('win', 'w'),
      item('due', 'd'),
      item('slipping', 's1'),
      item('slipping', 's2'),
      item('intention', 'i1'),
      item('intention', 'i2'),
      item('question', 'q'),
    ];
    const lines = groupNext(many, 5).flatMap((g) => g.items.map((i) => i.line));
    expect(lines).toEqual(['i1', 'i2', 's1', 's2', 'd']);
  });

  it('without a limit keeps them all, and an empty Next has no groups', () => {
    expect(groupNext([item('win', 'w'), item('win', 'v')]).flatMap((g) => g.items)).toHaveLength(2);
    expect(groupNext([])).toEqual([]);
  });

  it('labels each kind in plain words', () => {
    expect(NEXT_LABEL.intention).toBe('You meant to');
    expect(NEXT_LABEL.slipping).toBe('Slipping');
    expect(NEXT_LABEL.due).toBe('Due');
  });
});

describe('where a Next item opens', () => {
  it('a Task opens in Todo', () => {
    expect(nextLink(item('due', 'x', { source_id: 't 1', source_module: 'todo' }), null)).toBe(
      'mnemora://todo?task=t%201',
    );
  });

  it('an Entry opens on its Page', () => {
    expect(
      nextLink(item('intention', 'x', { source_id: 'e1', source_module: 'journal' }), '2026-12-14'),
    ).toBe('mnemora://journal?date=2026-12-14&entry=e1');
  });

  it('an Entry without a known day opens the Journal', () => {
    expect(
      nextLink(item('intention', 'x', { source_id: 'e1', source_module: 'journal' }), null),
    ).toBe('mnemora://journal');
  });

  it('an item about nothing in particular opens nothing', () => {
    expect(nextLink(item('question', 'x'), null)).toBeNull();
    expect(
      nextLink(item('question', 'x', { source_id: 'a', source_module: 'other' }), null),
    ).toBeNull();
  });
});

describe('focusAfterDismiss', () => {
  // Keys in display order across groups: a, b | c | d, e
  const all = ['a', 'b', 'c', 'd', 'e'];
  it('tries the row after, then the one before, for a middle item', () => {
    expect(focusAfterDismiss(all, 'd')).toEqual(['e', 'c']);
  });
  it('crosses into the next group for the last item of a group', () => {
    expect(focusAfterDismiss(all, 'b')).toEqual(['c', 'a']);
    expect(focusAfterDismiss(all, 'c')).toEqual(['d', 'b']);
  });
  it('has only the one before for the last item overall', () => {
    expect(focusAfterDismiss(all, 'e')).toEqual(['d']);
  });
  it('has none when alone or unknown', () => {
    expect(focusAfterDismiss(['a'], 'a')).toEqual([]);
    expect(focusAfterDismiss(['a'], 'z')).toEqual([]);
  });
});
