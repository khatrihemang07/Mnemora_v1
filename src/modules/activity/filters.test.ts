import { describe, expect, it } from 'vitest';
import type { ActivityKind, ActivityOptions } from '../../lib/ipc/bindings';
import type { SearchRange } from '../../lib/time/search-range';
import {
  type ActivityFilters,
  activeCount,
  canClear,
  clearFilters,
  isFiltered,
  kindOn,
  NO_FILTERS,
  parseSaved,
  rangeDays,
  serialize,
  setKind,
  stillThere,
  summaryParts,
  toggled,
  toQuery,
} from './filters';

const done: ActivityKind = { module: 'todo', kind: 'done', label: 'Done', hidden: false };
const edited: ActivityKind = { module: 'todo', kind: 'edited', label: 'Edited', hidden: false };
const reordered: ActivityKind = {
  module: 'todo',
  kind: 'reordered',
  label: 'Reordered',
  hidden: true,
};
const todoDeleted: ActivityKind = {
  module: 'todo',
  kind: 'deleted',
  label: 'Deleted',
  hidden: false,
};
const entryDeleted: ActivityKind = {
  module: 'journal',
  kind: 'deleted',
  label: 'Deleted',
  hidden: false,
};
const kinds = [done, edited, reordered, todoDeleted, entryDeleted];
const TODAY = '2026-12-03';
const RANGE: SearchRange = { from: '2026-11-27', to: TODAY, preset: 'week' };

const options: ActivityOptions = {
  modules: ['journal', 'todo'],
  kinds,
  devices: [
    { id: 'me', name: 'Mac', this_device: true },
    { id: 'px', name: 'Phone', this_device: false },
  ],
};

describe('kinds', () => {
  it('shows a kind as it comes: on, but a hidden-by-default one off', () => {
    expect(kindOn(NO_FILTERS, done)).toBe(true);
    expect(kindOn(NO_FILTERS, reordered)).toBe(false);
  });

  it('counts a kind that was ticked or unticked against its default, and stops counting it once undone', () => {
    const f = setKind(setKind(NO_FILTERS, reordered, true), done, false);
    expect(kindOn(f, reordered)).toBe(true);
    expect(kindOn(f, done)).toBe(false);
    expect(activeCount(f)).toBe(2);
    expect(activeCount(setKind(f, done, true))).toBe(1);
    expect(activeCount(setKind(setKind(f, done, true), reordered, false))).toBe(0);
  });
});

describe('hidden by default', () => {
  const settingsKind: ActivityKind = {
    module: 'settings',
    kind: 'settings',
    label: 'Setting changed',
    hidden: true,
  };

  it('starts unticked and counts as no active filter, also for a value saved before the keys existed', () => {
    for (const f of [NO_FILTERS, parseSaved(JSON.stringify({ module: 'all', devices: [] }))]) {
      expect(kindOn(f, reordered)).toBe(false);
      expect(kindOn(f, settingsKind)).toBe(false);
      expect(kindOn(f, done)).toBe(true);
      expect(activeCount(f)).toBe(0);
      expect(toQuery(f, [...kinds, settingsKind]).kinds).toBeUndefined();
    }
  });
});

describe('a kind shared by two Modules', () => {
  it('is ticked for one Module without touching the other', () => {
    const f = setKind(NO_FILTERS, todoDeleted, false);
    expect(kindOn(f, todoDeleted)).toBe(false);
    expect(kindOn(f, entryDeleted)).toBe(true);
    expect(activeCount(f)).toBe(1);
    expect(f.kinds).toEqual({ 'todo:deleted': false });
  });

  it('asks for the other Module’s kind and not this Module’s', () => {
    const f = setKind(NO_FILTERS, todoDeleted, false);
    const asked = toQuery(f, kinds).kinds;
    expect(asked).toContain('journal:deleted');
    expect(asked).not.toContain('todo:deleted');
  });

  it('is told apart in the summary line', () => {
    const f = setKind(NO_FILTERS, entryDeleted, false);
    expect(summaryParts(f, options)).toEqual(['no Deleted in Journal']);
  });
});

describe('the badge and Clear', () => {
  it('counts kinds and devices, not the Module, the date or the search', () => {
    const f: ActivityFilters = {
      ...NO_FILTERS,
      module: 'todo',
      range: RANGE,
      words: 'milk',
      kinds: { 'todo:reordered': true },
      devices: ['px'],
    };
    expect(activeCount(f)).toBe(2);
    expect(activeCount({ ...NO_FILTERS, module: 'todo', range: RANGE, words: 'x' })).toBe(0);
  });

  it('clears the Module, kinds and devices but keeps the date and the search', () => {
    const f: ActivityFilters = {
      module: 'todo',
      kinds: { 'todo:done': false },
      devices: ['px'],
      byAi: false,
      range: RANGE,
      words: 'milk',
      item: null,
      itemTitle: '',
    };
    expect(canClear(f)).toBe(true);
    const cleared = clearFilters(f);
    expect(cleared).toEqual({ ...NO_FILTERS, range: RANGE, words: 'milk' });
    expect(canClear(cleared)).toBe(false);
    expect(isFiltered(cleared)).toBe(true);
    expect(isFiltered(NO_FILTERS)).toBe(false);
  });

  it('adds and removes a value from a list', () => {
    expect(toggled(['a'], 'b')).toEqual(['a', 'b']);
    expect(toggled(['a', 'b'], 'a')).toEqual(['b']);
  });
});

describe('the question', () => {
  it('asks for everything as it comes with no kinds, so hidden kinds stay out', () => {
    const q = toQuery(NO_FILTERS, kinds);
    expect(q).toEqual({ modules: [], devices: [] });
    expect(q.kinds).toBeUndefined();
  });

  it('names the ticked kinds once any was changed, a hidden one included when ticked', () => {
    const f = setKind(setKind(NO_FILTERS, reordered, true), edited, false);
    expect(toQuery(f, kinds).kinds).toEqual([
      'todo:done',
      'todo:reordered',
      'todo:deleted',
      'journal:deleted',
    ]);
  });

  it('carries the Module, devices, search words and days', () => {
    const f: ActivityFilters = {
      ...NO_FILTERS,
      module: 'todo',
      devices: ['px'],
      words: '  oat milk ',
      range: RANGE,
    };
    expect(toQuery(f, kinds)).toEqual({
      modules: ['todo'],
      devices: ['px'],
      words: 'oat milk',
      from: RANGE.from,
      to: RANGE.to,
    });
  });
});

describe('dates', () => {
  it('turns the search range into days, and no range into none', () => {
    expect(rangeDays(null)).toEqual({});
    expect(rangeDays(RANGE)).toEqual({ from: '2026-11-27', to: TODAY });
  });

  it('counts a range as narrowing the page, though not as a filter Clear takes off', () => {
    const f = { ...NO_FILTERS, range: RANGE };
    expect(isFiltered(f)).toBe(true);
    expect(canClear(f)).toBe(false);
  });
});

describe('saved filters', () => {
  it('round-trips everything but what the search view holds', () => {
    const f: ActivityFilters = {
      module: 'todo',
      kinds: { 'todo:reordered': true },
      devices: ['px'],
      byAi: false,
      range: RANGE,
      words: 'milk',
      item: null,
      itemTitle: '',
    };
    expect(parseSaved(serialize(f))).toEqual({ ...f, range: null, words: '' });
    expect(parseSaved('{"module":"todo","range":"7"}').range).toBeNull();
  });

  it('reads nothing, nonsense and the wrong shapes as how it comes', () => {
    expect(parseSaved('')).toEqual(NO_FILTERS);
    expect(parseSaved(undefined)).toEqual(NO_FILTERS);
    expect(parseSaved('{oops')).toEqual(NO_FILTERS);
    expect(parseSaved('{"module":4,"kinds":[1],"devices":"x"}')).toEqual(NO_FILTERS);
  });

  it('ignores a `sources` value saved by an older version', () => {
    const saved = parseSaved('{"module":"todo","devices":["px"],"sources":["widget","sync"]}');
    expect(saved).toEqual({ ...NO_FILTERS, module: 'todo', devices: ['px'] });
    expect('sources' in saved).toBe(false);
    expect(serialize(saved)).not.toContain('sources');
  });

  it('drops a Module, kind or device that is gone', () => {
    const f: ActivityFilters = {
      ...NO_FILTERS,
      module: 'notes',
      kinds: { 'todo:done': false, 'todo:nope': true, done: true },
      devices: ['px', 'gone'],
    };
    expect(stillThere(f, options)).toEqual({
      ...NO_FILTERS,
      kinds: { 'todo:done': false },
      devices: ['px'],
    });
  });
});

describe('the summary line', () => {
  it('says what narrows the page', () => {
    const f: ActivityFilters = {
      ...NO_FILTERS,
      module: 'todo',
      kinds: { 'todo:reordered': true, 'todo:done': false },
      devices: ['me'],
    };
    expect(summaryParts(f, options)).toEqual(['Todo', 'with Reordered', 'no Done', 'Mac']);
  });
});

describe('showing only one item', () => {
  const task = { module: 'todo', entity: 'task', id: 't1' };
  const only = { ...NO_FILTERS, item: task, itemTitle: 'Pay rent' };

  it('asks Rust for that item alone, without the title', () => {
    expect(toQuery(only, []).item).toEqual(task);
    expect(toQuery(NO_FILTERS, []).item).toBeUndefined();
  });

  it('counts as a filter that Clear takes off', () => {
    expect(isFiltered(only)).toBe(true);
    expect(canClear(only)).toBe(true);
    expect(clearFilters(only).item).toBeNull();
  });

  it('is never saved on the device, like the search words', () => {
    expect(serialize(only)).toBe(serialize(NO_FILTERS));
    expect(parseSaved(serialize(only)).item).toBeNull();
  });

  it('says what it narrows to, in the phone’s summary', () => {
    expect(summaryParts(only, undefined)).toContain('only Pay rent');
  });
});

describe('AI changes filter', () => {
  const f: ActivityFilters = { ...NO_FILTERS, byAi: true };

  it('asks for by_ai only when on', () => {
    expect(toQuery(f, []).by_ai).toBe(true);
    expect('by_ai' in toQuery(NO_FILTERS, [])).toBe(false);
  });

  it('counts, clears, summarises and is saved', () => {
    expect(activeCount(f)).toBe(1);
    expect(canClear(f)).toBe(true);
    expect(clearFilters(f).byAi).toBe(false);
    expect(summaryParts(f, undefined)).toEqual(['AI changes']);
    expect(parseSaved(serialize(f)).byAi).toBe(true);
    expect(parseSaved('{"module":"all"}').byAi).toBe(false);
  });
});
