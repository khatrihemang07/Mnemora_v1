import { describe, expect, it } from 'vitest';
import type { ActivityRowView, ActivityTimeline } from '../ipc/bindings';
import { HISTORY_PAGE, historyRows, itemHistoryQuery } from './queries';

const row = (key: string): ActivityRowView => ({ key }) as ActivityRowView;
const page = (keys: string[], next: string | null): ActivityTimeline => ({
  days: [{ date: '2026-12-03', weekday: 'Thu', rows: keys.map(row) }],
  next,
  top: null,
});

describe('an item’s History pages', () => {
  const query = itemHistoryQuery({ module: 'journal', entity: 'entry', id: 'e1' });

  it('asks for the next page by the last page’s cursor, and stops at the end', () => {
    const more = query.getNextPageParam?.(page(['a'], 'cur-1'), [], null, []);
    expect(more).toBe('cur-1');
    expect(query.getNextPageParam?.(page(['a'], null), [], null, [])).toBeUndefined();
  });

  it('reads a page at a time, not the whole story at once', () => {
    expect(HISTORY_PAGE).toBeLessThanOrEqual(200);
  });

  it('lays every page’s rows end to end, newest first', () => {
    const rows = historyRows([page(['a', 'b'], 'c1'), page(['c'], null)]);
    expect(rows.map((r) => r.key)).toEqual(['a', 'b', 'c']);
    expect(historyRows(undefined)).toEqual([]);
  });
});
