import { describe, expect, it } from 'vitest';
import { BURST_MS, type FoldRow, foldBursts } from './fold';

const MIN = 60_000;
const row = (key: string, minutesAgo: number, id = 'a'): FoldRow => ({
  key,
  at: 1_000_000_000 - minutesAgo * MIN,
  item: { module: 'todo', entity: 'task', id },
});

describe('foldBursts', () => {
  it('folds rows of the same item up to ten minutes apart', () => {
    const folded = foldBursts([row('3', 0), row('2', 4), row('1', 10)]);
    expect(folded).toHaveLength(1);
    expect(folded[0]).toMatchObject({
      kind: 'burst',
      rows: [{ key: '3' }, { key: '2' }, { key: '1' }],
    });
  });

  it('does not fold rows eleven minutes apart', () => {
    const folded = foldBursts([row('2', 0), row('1', 11)]);
    expect(folded.map((f) => f.kind)).toEqual(['row', 'row']);
  });

  it('measures from the row before, so a chain of short gaps stays one burst', () => {
    const folded = foldBursts([row('4', 0), row('3', 9), row('2', 18), row('1', 27)]);
    expect(folded).toHaveLength(1);
  });

  it('does not fold different items, nor items split by another row', () => {
    const folded = foldBursts([row('3', 0, 'a'), row('2', 1, 'b'), row('1', 2, 'a')]);
    expect(folded.map((f) => f.kind)).toEqual(['row', 'row', 'row']);
  });

  it('keeps a lone row as a row and gives a burst a key from its newest row', () => {
    const [lone] = foldBursts([row('only', 0)]);
    expect(lone).toEqual({ kind: 'row', key: 'only', row: row('only', 0) });
    const [burst] = foldBursts([row('n', 0), row('o', 1)]);
    expect(burst?.key).toBe('burst:n');
  });

  it('uses ten minutes as the gap', () => {
    expect(BURST_MS).toBe(10 * MIN);
  });
});
