import { describe, expect, it } from 'vitest';
import type { Entry, Page } from '../../lib/ipc/bindings';
import {
  arrivedIds,
  isAtEnd,
  pageSignature,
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
const page = (...entries: Entry[]): Page => ({
  date: '2026-10-20',
  entry_count: entries.length,
  word_count: entries.length,
  entries,
});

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

describe('RemoteWatch', () => {
  const today = (...ids: string[]) => page(...ids.map((id) => entry(id)));

  it('says nothing when no change was announced (this device wrote it)', () => {
    const w = new RemoteWatch();
    expect(w.land(today('a'), [], 0)).toBeNull();
  });

  it('reports arrivals and whether the view was at the end when the change was announced', () => {
    const w = new RemoteWatch();
    w.announce(today('a'), true, 1000);
    expect(w.land(today('a', 'b', 'c'), [], 1500)).toEqual({ arrived: ['b', 'c'], follow: true });
  });

  it('keeps the first at-end value while more announcements stack up', () => {
    const w = new RemoteWatch();
    w.announce(today('a'), true, 1000);
    w.announce(today('a'), false, 1100);
    expect(w.land(today('a', 'b'), [], 1200)).toEqual({ arrived: ['b'], follow: true });
  });

  it('reports an edit as a follow with no arrivals', () => {
    const w = new RemoteWatch();
    w.announce(page(entry('a', 1)), true, 0);
    expect(w.land(page(entry('a', 2)), [], 10)).toEqual({ arrived: [], follow: true });
  });

  it('stays quiet when Today did not change (another Page changed)', () => {
    const w = new RemoteWatch();
    w.announce(today('a'), true, 0);
    expect(w.land(today('a'), [], 10)).toBeNull();
    expect(w.land(today('a', 'b'), [], 20)).toBeNull(); // consumed: a later local write is not remote
  });

  it('does not count the Entry this device is writing', () => {
    const w = new RemoteWatch();
    w.announce(today('a'), false, 0);
    expect(w.land(today('a', 'b', 'c'), ['c'], 10)).toEqual({ arrived: ['b'], follow: false });
  });

  it('forgets an announcement no refetch answered', () => {
    const w = new RemoteWatch();
    w.announce(today('a'), true, 0);
    expect(w.land(today('a', 'b'), [], 60_000)).toBeNull();
  });

  it('can wait for a refetch that is still running', () => {
    const w = new RemoteWatch();
    w.announce(today('a'), true, 0);
    expect(w.land(today('a'), [], 10, true)).toBeNull();
    expect(w.land(today('a', 'b'), [], 20)).toEqual({ arrived: ['b'], follow: true });
  });
});
