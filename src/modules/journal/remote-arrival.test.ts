import { describe, expect, it } from 'vitest';
import type { Entry, Page } from '../../lib/ipc/bindings';
import {
  arrivedIds,
  isAtEnd,
  pageSignature,
  pagesSignature,
  RemoteWatch,
  unseenAfterScroll,
} from './remote-arrival';

const entry = (id: string, updated_at = 1): Entry => ({
  id,
  page_date: '2026-10-20',
  body: id,
  written_at: 0,
  written_offset_min: 0,
  written_tz: 'UTC',
  edited_at: null,
  word_count: 1,
  created_at: 0,
  updated_at,
});
const dayPage = (date: string, ...entries: Entry[]): Page => ({
  date,
  entry_count: entries.length,
  word_count: entries.length,
  entries,
});
const page = (...entries: Entry[]): Page => dayPage('2026-10-20', ...entries);

describe('isAtEnd', () => {
  // The list is 3000 px tall including 100 px of room kept after the last row; the view is 800 px.
  it('is true within the tolerance of the real end', () => {
    expect(isAtEnd(2100, 800, 3000, 100)).toBe(true); // 2100 + 800 = 2900 = 3000 - 100
    expect(isAtEnd(2080, 800, 3000, 100)).toBe(true); // 20 px short
    expect(isAtEnd(2060, 800, 3000, 100)).toBe(false); // 40 px short
  });
  it('is true when the list is shorter than the view', () => {
    expect(isAtEnd(0, 800, 500, 100)).toBe(true);
  });
});

describe('arrivedIds', () => {
  it('lists Entries that were not on the Page before, in Page order', () => {
    const now = page(entry('a'), entry('b'), entry('c'));
    expect(arrivedIds(new Set(['a']), now, [])).toEqual(['b', 'c']);
  });
  it('skips the Entry this device just wrote', () => {
    const now = page(entry('a'), entry('b'));
    expect(arrivedIds(new Set(), now, ['b', null])).toEqual(['a']);
  });
  it('is empty for no Page', () => {
    expect(arrivedIds(new Set(['a']), undefined, [])).toEqual([]);
  });
});

describe('pageSignature', () => {
  it('changes with a new Entry or an edit, not with a re-read', () => {
    const before = pageSignature(page(entry('a', 1)));
    expect(pageSignature(page(entry('a', 1)))).toBe(before);
    expect(pageSignature(page(entry('a', 2)))).not.toBe(before);
    expect(pageSignature(page(entry('a', 1), entry('b')))).not.toBe(before);
  });
  it('is stable for a missing Page', () => {
    expect(pageSignature(undefined)).toBe(pageSignature(page()));
  });
});

describe('unseenAfterScroll', () => {
  it('drops the ids that are in view and ones that are gone', () => {
    const seen = new Set(['b']);
    expect(
      unseenAfterScroll(
        ['a', 'b', 'c'],
        (id) => seen.has(id),
        (id) => id !== 'c',
      ),
    ).toEqual(['a']);
  });
});

describe('pagesSignature', () => {
  it('changes when any loaded Page changes, not with a re-read', () => {
    const a = dayPage('2026-10-19', entry('a', 1));
    const b = dayPage('2026-10-20', entry('b'));
    const before = pagesSignature([a, b]);
    expect(pagesSignature([a, b])).toBe(before);
    expect(pagesSignature([dayPage('2026-10-19', entry('a', 2)), b])).not.toBe(before);
    expect(pagesSignature([a, b, dayPage('2026-10-21')])).not.toBe(before);
  });
});

describe('RemoteWatch', () => {
  const TODAY = '2026-10-20';
  const feedOf = (todayIds: string[], earlier: Entry[] = []) => [
    dayPage('2026-10-19', ...earlier),
    dayPage(TODAY, ...todayIds.map((id) => entry(id))),
  ];

  it('says nothing when no change was announced (this device wrote it)', () => {
    const w = new RemoteWatch();
    expect(w.land(feedOf(['a']), TODAY, [], 0)).toBeNull();
  });

  it('reports arrivals and whether the view was at the end when the change was announced', () => {
    const w = new RemoteWatch();
    w.announce(feedOf(['a']), TODAY, true, 1000);
    expect(w.land(feedOf(['a', 'b', 'c']), TODAY, [], 1500)).toEqual({
      arrived: ['b', 'c'],
      follow: true,
    });
  });

  it('keeps the first at-end value while more announcements stack up', () => {
    const w = new RemoteWatch();
    w.announce(feedOf(['a']), TODAY, true, 1000);
    w.announce(feedOf(['a']), TODAY, false, 1100);
    expect(w.land(feedOf(['a', 'b']), TODAY, [], 1200)).toEqual({ arrived: ['b'], follow: true });
  });

  it('reports an edit as a follow with no arrivals', () => {
    const w = new RemoteWatch();
    w.announce([dayPage(TODAY, entry('a', 1))], TODAY, true, 0);
    expect(w.land([dayPage(TODAY, entry('a', 2))], TODAY, [], 10)).toEqual({
      arrived: [],
      follow: true,
    });
  });

  it('at the end, follows a change on an earlier day without counting arrivals', () => {
    const w = new RemoteWatch();
    w.announce(feedOf(['a']), TODAY, true, 0);
    expect(w.land(feedOf(['a'], [entry('y')]), TODAY, [], 10)).toEqual({
      arrived: [],
      follow: true,
    });
  });

  it('not at the end, ignores a change on an earlier day (no pill, no scroll)', () => {
    const w = new RemoteWatch();
    w.announce(feedOf(['a']), TODAY, false, 0);
    expect(w.land(feedOf(['a'], [entry('y')]), TODAY, [], 10)).toBeNull();
    expect(w.land(feedOf(['a', 'b']), TODAY, [], 20)).toBeNull(); // consumed
  });

  it('stays quiet when nothing loaded changed', () => {
    const w = new RemoteWatch();
    w.announce(feedOf(['a']), TODAY, true, 0);
    expect(w.land(feedOf(['a']), TODAY, [], 10)).toBeNull();
  });

  it('counts only Today when both Today and an earlier day gained Entries', () => {
    const w = new RemoteWatch();
    w.announce(feedOf(['a']), TODAY, false, 0);
    expect(w.land(feedOf(['a', 'b'], [entry('y')]), TODAY, [], 10)).toEqual({
      arrived: ['b'],
      follow: false,
    });
  });

  it('does not count the Entry this device is writing', () => {
    const w = new RemoteWatch();
    w.announce(feedOf(['a']), TODAY, false, 0);
    expect(w.land(feedOf(['a', 'b', 'c']), TODAY, ['c'], 10)).toEqual({
      arrived: ['b'],
      follow: false,
    });
  });

  it('forgets an announcement no refetch answered', () => {
    const w = new RemoteWatch();
    w.announce(feedOf(['a']), TODAY, true, 0);
    expect(w.land(feedOf(['a', 'b']), TODAY, [], 60_000)).toBeNull();
  });

  it('can wait for a refetch that is still running', () => {
    const w = new RemoteWatch();
    w.announce(feedOf(['a']), TODAY, true, 0);
    expect(w.land(feedOf(['a']), TODAY, [], 10, true)).toBeNull();
    expect(w.land(feedOf(['a', 'b']), TODAY, [], 20)).toEqual({ arrived: ['b'], follow: true });
  });
});
