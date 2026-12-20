import { describe, expect, it } from 'vitest';
import type { Page } from '../../lib/ipc/bindings';
import {
  type FeedEntryRef,
  type FocusState,
  feedEntries,
  focusReducer,
  NO_FOCUS,
  newestEntryId,
  pastEnd,
} from './focus-nav';

const e = (id: string, date: string): FeedEntryRef => ({ id, date });
// Feed order, top to bottom: oldest Page first, oldest Entry first within a Page.
const entries = [
  e('o1', '2026-10-01'),
  e('y1', '2026-10-19'),
  e('t1', '2026-10-20'),
  e('t2', '2026-10-20'),
  e('f1', '2026-10-21'),
];
const on = (id: string): FocusState => ({ id, wantsMore: false });

describe('↑ and ↓', () => {
  it('walk the Entries across Pages in feed order', () => {
    let s = on('y1');
    s = focusReducer(s, { type: 'down' }, entries);
    expect(s.id).toBe('t1');
    s = focusReducer(s, { type: 'down' }, entries);
    expect(s.id).toBe('t2');
    s = focusReducer(s, { type: 'up' }, entries);
    s = focusReducer(s, { type: 'up' }, entries);
    expect(s.id).toBe('y1');
  });
  it('stop at the bottom', () => {
    expect(focusReducer(on('f1'), { type: 'down' }, entries)).toEqual(on('f1'));
  });
  it('ask for older Pages at the top, and move on once they are loaded', () => {
    const atTop = focusReducer(on('o1'), { type: 'up' }, entries);
    expect(atTop).toEqual({ id: 'o1', wantsMore: true });
    const more = [e('o0', '2026-09-30'), ...entries];
    expect(focusReducer(atTop, { type: 'up' }, more)).toEqual(on('o0'));
  });
  it('do nothing while nothing is focused', () => {
    expect(focusReducer(NO_FOCUS, { type: 'down' }, entries)).toEqual(NO_FOCUS);
    expect(focusReducer(NO_FOCUS, { type: 'up' }, entries)).toEqual(NO_FOCUS);
  });
});

describe('Enter and Esc', () => {
  it('keep the Entry focused through editing', () => {
    let s = on('t2');
    s = focusReducer(s, { type: 'edit', id: 't2' }, entries);
    expect(s.id).toBe('t2');
    s = focusReducer(s, { type: 'stop-edit' }, entries);
    expect(s.id).toBe('t2');
    expect(focusReducer(s, { type: 'up' }, entries).id).toBe('t1');
  });
  it('a click that opens an editor takes the focus there', () => {
    expect(focusReducer(on('t1'), { type: 'edit', id: 'y1' }, entries).id).toBe('y1');
  });
});

describe('from the composer', () => {
  it('lands on the last Entry of Today, not a future Page', () => {
    expect(focusReducer(NO_FOCUS, { type: 'from-composer', today: '2026-10-20' }, entries).id).toBe(
      't2',
    );
  });
  it('falls back to the last Entry of the newest earlier Page when Today is empty', () => {
    const noToday = entries.filter((x) => x.date !== '2026-10-20');
    expect(newestEntryId(noToday, '2026-10-20')).toBe('y1');
  });
  it('does nothing when only future Pages are loaded, or none', () => {
    expect(newestEntryId([e('f1', '2026-10-21')], '2026-10-20')).toBeNull();
    expect(newestEntryId([], '2026-10-20')).toBeNull();
    expect(focusReducer(NO_FOCUS, { type: 'from-composer', today: '2026-10-20' }, [])).toEqual(
      NO_FOCUS,
    );
  });
});

describe('deleting', () => {
  it('moves focus to the next Entry, or the previous one at the end', () => {
    expect(focusReducer(on('t1'), { type: 'deleted', id: 't1' }, entries).id).toBe('t2');
    expect(focusReducer(on('f1'), { type: 'deleted', id: 'f1' }, entries).id).toBe('t2');
  });
  it('leaves nothing focused when it was the only Entry', () => {
    expect(focusReducer(on('a'), { type: 'deleted', id: 'a' }, [e('a', 'x')])).toEqual(NO_FOCUS);
  });
  it('ignores the deletion of an Entry that is not focused', () => {
    expect(focusReducer(on('t1'), { type: 'deleted', id: 'y1' }, entries)).toEqual(on('t1'));
  });
});

describe('focus and clear', () => {
  it('follow where focus lands and where it leaves', () => {
    expect(focusReducer(NO_FOCUS, { type: 'focus', id: 'y1' }, entries).id).toBe('y1');
    expect(focusReducer(on('y1'), { type: 'clear' }, entries)).toEqual(NO_FOCUS);
  });
});

describe('feedEntries', () => {
  it('lists the Entries as the feed shows them: oldest Page first, Entries in order', () => {
    const entry = (id: string) => ({ id }) as unknown as Page['entries'][number];
    const page = (date: string, ids: string[]): Page => ({
      date,
      entry_count: ids.length,
      word_count: 0,
      entries: ids.map(entry),
    });
    // Loaded Pages arrive newest first.
    const loaded = [
      page('2026-10-21', ['f1']),
      page('2026-10-20', ['t1', 't2']),
      page('2026-10-19', ['y1']),
    ];
    expect(feedEntries(loaded)).toEqual([
      e('y1', '2026-10-19'),
      e('t1', '2026-10-20'),
      e('t2', '2026-10-20'),
      e('f1', '2026-10-21'),
    ]);
  });
});

describe('pastEnd', () => {
  it('is true on the last Entry of the feed, where ↓ goes back to the composer', () => {
    expect(pastEnd({ id: 'f1', wantsMore: false }, entries)).toBe(true);
  });

  it('is false on any other Entry, with no focus, or for an Entry that is not loaded', () => {
    expect(pastEnd({ id: 't2', wantsMore: false }, entries)).toBe(false);
    expect(pastEnd(NO_FOCUS, entries)).toBe(false);
    expect(pastEnd({ id: 'gone', wantsMore: false }, entries)).toBe(false);
  });
});

describe('the Page in view', () => {
  it('lands on the newest Entry of that Page, or the one before it when it has none', () => {
    expect(newestEntryId(entries, '2026-10-20')).toBe('t2');
    expect(newestEntryId(entries, '2026-10-19')).toBe('y1');
    expect(newestEntryId(entries, '2026-10-10')).toBe('o1');
  });
});
