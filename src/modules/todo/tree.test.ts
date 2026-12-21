import { describe, expect, it } from 'vitest';
import { moveRing } from './task-keymap';
import { hasChildren, showsParentLine, subtreeIds, visibleRows } from './tree';

const row = (id: string, depth: number, collapsed = false) => ({ id, depth, collapsed });
const ids = (rows: { id: string }[]) => rows.map((r) => r.id);

describe('visibleRows', () => {
  it('shows every row when nothing is folded', () => {
    const rows = [row('a', 0), row('b', 1), row('c', 2), row('d', 0)];
    expect(ids(visibleRows(rows))).toEqual(['a', 'b', 'c', 'd']);
  });

  it('hides every descendant of a collapsed row, at any depth', () => {
    const rows = [row('a', 0, true), row('b', 1), row('c', 2), row('d', 0)];
    expect(ids(visibleRows(rows))).toEqual(['a', 'd']);
  });

  it('keeps siblings of a collapsed Sub-task and what comes after', () => {
    const rows = [row('a', 0), row('b', 1, true), row('c', 2), row('e', 1), row('d', 0)];
    expect(ids(visibleRows(rows))).toEqual(['a', 'b', 'e', 'd']);
  });

  it('a collapsed row inside a collapsed one stays hidden with it', () => {
    const rows = [row('a', 0, true), row('b', 1, true), row('c', 2), row('d', 0)];
    expect(ids(visibleRows(rows))).toEqual(['a', 'd']);
  });
});

describe('row facts', () => {
  it('has children when its count is above zero', () => {
    expect(hasChildren({ child_total: 0 })).toBe(false);
    expect(hasChildren({ child_total: 2 })).toBe(true);
  });

  it('shows the parent line for a top-level row that has a parent', () => {
    expect(showsParentLine({ parent_title: 'Trip', depth: 0 }, true)).toBe(true);
    expect(showsParentLine({ parent_title: 'Trip', depth: 1 }, true)).toBe(false);
    expect(showsParentLine({ parent_title: null, depth: 0 }, true)).toBe(false);
  });

  it('never shows the parent line on desktop', () => {
    expect(showsParentLine({ parent_title: 'Trip', depth: 0 }, false)).toBe(false);
  });
});

describe('subtreeIds', () => {
  const rows = [row('a', 0), row('b', 1), row('c', 2), row('d', 1), row('e', 0)];
  it('is the row and every deeper row after it', () => {
    expect(subtreeIds(rows, 'a')).toEqual(['a', 'b', 'c', 'd']);
    expect(subtreeIds(rows, 'b')).toEqual(['b', 'c']);
    expect(subtreeIds(rows, 'e')).toEqual(['e']);
  });
  it('is empty for an unknown id', () => {
    expect(subtreeIds(rows, 'zz')).toEqual([]);
  });
});

describe('the focus ring over folded rows', () => {
  it('walks only the rows that are drawn', () => {
    const rows = [row('a', 0, true), row('b', 1), row('c', 2), row('d', 0)];
    const ids = visibleRows(rows).map((r) => r.id);
    expect(moveRing(ids, 'a', 'down')).toBe('d');
    expect(moveRing(ids, 'd', 'up')).toBe('a');
  });
});
