import { describe, expect, it } from 'vitest';
import type { ActivityKind, ActivityOptions } from '../../lib/ipc/bindings';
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
  rangeLabel,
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

const options: ActivityOptions = {
  modules: ['journal', 'todo'],
  kinds,
  devices: [
    { id: 'me', name: 'Mac', this_device: true },
    { id: 'px', name: 'Phone', this_device: false },
  ],
  sources: [{ id: 'widget', label: 'Widget' }],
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
      expect(toQuery(f, [...kinds, settingsKind], TODAY).kinds).toBeUndefined();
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
    const asked = toQuery(f, kinds, TODAY).kinds;
    expect(asked).toContain('journal:deleted');
    expect(asked).not.toContain('todo:deleted');
  });

  it('is told apart in the summary line', () => {
    const f = setKind(NO_FILTERS, entryDeleted, false);
    expect(summaryParts(f, options)).toEqual(['no Deleted in Journal']);
  });
});

describe('the badge and Clear', () => {
  it('counts kinds, devices and sources, not the Module, the date or the search', () => {
    const f: ActivityFilters = {
      ...NO_FILTERS,
      module: 'todo',
      range: 'today',
      words: 'milk',
      kinds: { 'todo:reordered': true },
      devices: ['px'],
      sources: ['widget'],
    };
    expect(activeCount(f)).toBe(3);
    expect(activeCount({ ...NO_FILTERS, module: 'todo', range: 'today', words: 'x' })).toBe(0);
  });

  it('clears the Module, kinds, devices and sources but keeps the date and the search', () => {
    const f: ActivityFilters = {
      module: 'todo',
      kinds: { 'todo:done': false },
      devices: ['px'],
      sources: ['widget'],
      range: '7',
      words: 'milk',
      item: null,
      itemTitle: '',
    };
    expect(canClear(f)).toBe(true);
    const cleared = clearFilters(f);
    expect(cleared).toEqual({ ...NO_FILTERS, range: '7', words: 'milk' });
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
    const q = toQuery(NO_FILTERS, kinds, TODAY);
    expect(q).toEqual({ modules: [], devices: [], sources: [] });
    expect(q.kinds).toBeUndefined();
  });

  it('names the ticked kinds once any was changed, a hidden one included when ticked', () => {
    const f = setKind(setKind(NO_FILTERS, reordered, true), edited, false);
    expect(toQuery(f, kinds, TODAY).kinds).toEqual([
      'todo:done',
      'todo:reordered',
      'todo:deleted',
      'journal:deleted',
    ]);
  });

  it('carries the Module, devices, sources, search words and days', () => {
    const f: ActivityFilters = {
      ...NO_FILTERS,
      module: 'todo',
      devices: ['px'],
      sources: ['sync'],
      words: '  oat milk ',
      range: 'yesterday',
    };
    expect(toQuery(f, kinds, TODAY)).toEqual({
      modules: ['todo'],
      devices: ['px'],
      sources: ['sync'],
      words: 'oat milk',
      from: '2026-12-02',
      to: '2026-12-02',
    });
  });
});

describe('dates', () => {
  it('turns each preset into days', () => {
    expect(rangeDays('any', TODAY)).toEqual({});
    expect(rangeDays('today', TODAY)).toEqual({ from: TODAY, to: TODAY });
    expect(rangeDays('7', TODAY)).toEqual({ from: '2026-11-27', to: TODAY });
    expect(rangeDays('30', TODAY)).toEqual({ from: '2026-11-04', to: TODAY });
    expect(rangeDays('2026-11-30', TODAY)).toEqual({ from: '2026-11-30', to: '2026-11-30' });
  });

  it('labels the chip', () => {
    expect(rangeLabel('any', TODAY)).toBe('Any date');
    expect(rangeLabel('30', TODAY)).toBe('Last 30 days');
    expect(rangeLabel('2026-11-30', TODAY)).toMatch(/Mon 30 Nov/);
  });
});

describe('saved filters', () => {
  it('round-trips everything but the search words', () => {
    const f: ActivityFilters = {
      module: 'todo',
      kinds: { 'todo:reordered': true },
      devices: ['px'],
      sources: [],
      range: '7',
      words: 'milk',
      item: null,
      itemTitle: '',
    };
    expect(parseSaved(serialize(f))).toEqual({ ...f, words: '' });
  });

  it('reads nothing, nonsense and the wrong shapes as how it comes', () => {
    expect(parseSaved('')).toEqual(NO_FILTERS);
    expect(parseSaved(undefined)).toEqual(NO_FILTERS);
    expect(parseSaved('{oops')).toEqual(NO_FILTERS);
    expect(parseSaved('{"module":4,"kinds":[1],"devices":"x"}')).toEqual(NO_FILTERS);
  });

  it('drops a Module, kind, device or source that is gone', () => {
    const f: ActivityFilters = {
      ...NO_FILTERS,
      module: 'notes',
      kinds: { 'todo:done': false, 'todo:nope': true, done: true },
      devices: ['px', 'gone'],
      sources: ['widget', 'old'],
    };
    expect(stillThere(f, options)).toEqual({
      ...NO_FILTERS,
      kinds: { 'todo:done': false },
      devices: ['px'],
      sources: ['widget'],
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
    expect(toQuery(only, [], '2026-12-03').item).toEqual(task);
    expect(toQuery(NO_FILTERS, [], '2026-12-03').item).toBeUndefined();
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
