import { describe, expect, it } from 'vitest';
import type { ActivityRowView } from '../../lib/ipc/bindings';
import { landingRow, walkRows } from './row-walk';
import type { TimelineItem } from './timeline';

const row = (key: string, nested = false): TimelineItem => ({
  kind: 'row',
  key,
  row: {} as ActivityRowView,
  nested,
  divided: false,
});
const items: TimelineItem[] = [
  { kind: 'explainer', key: 'explainer' },
  { kind: 'day', key: 'day:1', date: '2026-12-20', count: 3, more: false },
  row('a'),
  { kind: 'burst', key: 'b', rows: [], open: true, divided: true },
  row('b1', true),
  { kind: 'day', key: 'day:0', date: '2026-12-19', count: 1, more: false },
  row('c'),
];

describe('walkRows', () => {
  it('steps over day headings, through bursts and into their opened rows', () => {
    expect(walkRows(items, 'a', 'down')).toEqual({ key: 'b' });
    expect(walkRows(items, 'b', 'down')).toEqual({ key: 'b1' });
    expect(walkRows(items, 'b1', 'down')).toEqual({ key: 'c' });
    expect(walkRows(items, 'c', 'up')).toEqual({ key: 'b1' });
  });

  it('reports the end it ran into', () => {
    expect(walkRows(items, 'c', 'down')).toEqual({ edge: 'end' });
    expect(walkRows(items, 'a', 'up')).toEqual({ edge: 'start' });
  });

  it('has no rows to walk in an empty list', () => {
    expect(walkRows([items[0] as TimelineItem], null, 'down')).toBeNull();
  });
});

describe('landingRow', () => {
  it('is the newest row, after the explainer and the first day heading', () => {
    expect(landingRow(items)).toBe('a');
  });

  it('is nothing when no rows are loaded', () => {
    expect(landingRow([{ kind: 'explainer', key: 'explainer' }])).toBeNull();
  });
});
