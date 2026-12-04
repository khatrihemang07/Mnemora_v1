import { beforeEach, describe, expect, it } from 'vitest';
import type { ActivityRowView } from '../ipc/bindings';
import { provideActivityModules } from './modules';
import {
  historySubtitle,
  hueOf,
  isConflict,
  moduleLabel,
  originText,
  resolvePathOf,
  smallPrint,
  stampText,
  tagsOf,
  timeText,
} from './rows';

const row = (over: Partial<ActivityRowView> = {}): ActivityRowView => ({
  key: 'k',
  item: { module: 'todo', entity: 'task', id: 't1' },
  kind: 'done',
  at: 0,
  label: 'Done',
  detail: '',
  line: 'Done',
  excerpt: null,
  title: 'Water plants',
  date: null,
  status: 'open',
  device_id: 'me',
  device: 'Mac',
  this_device: true,
  source: null,
  existed: false,
  link: null,
  conflict: null,
  ...over,
});

const SOURCES = [
  { id: 'widget', label: 'Widget' },
  { id: 'quick_add', label: 'Quick add' },
  { id: 'automatic', label: 'Automatic' },
];

const icon = (() => null) as never;
beforeEach(() => {
  provideActivityModules([
    { id: 'todo', name: 'Todo', accentVar: '--hue-todo', icon },
    { id: 'ai', name: 'AI', accentVar: '--hue-ai', icon },
    { id: 'journal', name: 'Journal', accentVar: '--hue-journal', icon },
  ]);
});

describe('tagsOf', () => {
  it('shows only the Module for a plain row made here', () => {
    expect(tagsOf(row(), { oneModule: false })).toEqual([{ kind: 'module', text: 'Todo' }]);
  });

  it('shows nothing when the page is filtered to one Module and the row is plain', () => {
    expect(tagsOf(row(), { oneModule: true })).toEqual([]);
  });

  it('names another device and says it came via Sync', () => {
    const tags = tagsOf(row({ this_device: false, device: 'Pixel 8' }), { oneModule: true });
    expect(tags.map((t) => t.text)).toEqual(['Pixel 8', 'via Sync']);
  });

  it('words each source', () => {
    const texts = (source: string) =>
      tagsOf(row({ source }), { oneModule: true, sources: SOURCES }).map((t) => t.text);
    expect(texts('widget')).toEqual(['Widget']);
    expect(texts('quick_add')).toEqual(['Quick add']);
    expect(texts('automatic')).toEqual(['Automatic']);
  });

  it('shows a source Rust named that this window has no label for as the source itself', () => {
    expect(tagsOf(row({ source: 'imported' }), { oneModule: true }).map((t) => t.text)).toEqual([
      'imported',
    ]);
  });

  it('marks a row that already existed and a deleted item', () => {
    const tags = tagsOf(row({ existed: true, status: 'deleted' }), { oneModule: true });
    expect(tags.map((t) => t.kind)).toEqual(['existed', 'deleted']);
    expect(tags.map((t) => t.text)).toEqual(['Already existed', 'deleted']);
  });
});

describe('labels', () => {
  it('names Modules, with AI in capitals and an unknown Module capitalised', () => {
    expect(moduleLabel('ai')).toBe('AI');
    expect(moduleLabel('journal')).toBe('Journal');
    expect(moduleLabel('notes')).toBe('Notes');
  });

  it('takes a Module’s hue from its manifest, neutral when it has none', () => {
    expect(hueOf('todo')).toBe('--hue-todo');
    expect(hueOf('notes')).toBe('--hue-settings');
  });

  it('knows a Conflict row by the Conflict it still waits on', () => {
    expect(isConflict(row({ kind: 'conflict', conflict: 'c1' }))).toBe(true);
    expect(isConflict(row({ kind: 'conflict', conflict: null }))).toBe(false);
    expect(isConflict(row())).toBe(false);
  });

  it('sends Resolve to the Compare page of that Conflict', () => {
    expect(resolvePathOf(row({ conflict: 'abc-1' }))).toBe('/sync/conflicts/abc-1');
    expect(resolvePathOf(row({ conflict: null }))).toBe('/sync/conflicts');
  });

  it('formats a time as the Time format Preference says', () => {
    const ms = new Date(2026, 11, 3, 15, 5).getTime();
    expect(timeText(ms, '24h')).toBe('15:05');
    expect(timeText(ms, '12h')).toMatch(/^3:05 PM$/i);
  });
});

describe('a History line’s small print', () => {
  const now = new Date(2026, 11, 3, 18, 0);

  it('gives the time alone for today and the day with it for another', () => {
    expect(stampText(new Date(2026, 11, 3, 9, 40).getTime(), now, '24h')).toBe('09:40');
    expect(stampText(new Date(2026, 11, 2, 14, 2).getTime(), now, '24h')).toBe('Wed 2 Dec 14:02');
  });

  it('names the device and source only when they are not the default', () => {
    expect(originText(row())).toBe('');
    expect(
      originText(row({ this_device: false, device: 'Phone', source: 'widget' }), SOURCES),
    ).toBe('Phone · Widget · via Sync');
  });
});

describe('spaced separators', () => {
  it('puts a space each side of the dot in the panel’s line', () => {
    expect(historySubtitle('todo', 2)).toBe('Todo · History · 2 changes');
    expect(historySubtitle('journal', 1)).toBe('Journal · History · 1 change');
    expect(historySubtitle('ai', 0)).toBe('AI · History');
    expect(historySubtitle('todo', 50, true)).toBe('Todo · History · 50+ changes');
  });

  it('puts a space each side of the dot in a History line’s small print', () => {
    const now = new Date(2026, 11, 4, 12, 30);
    expect(smallPrint(row({ at: new Date(2026, 11, 4, 9, 40).getTime() }), now, '24h')).toBe(
      '09:40',
    );
    expect(
      smallPrint(
        row({ at: new Date(2026, 11, 4, 9, 40).getTime(), this_device: false, device: 'Pixel 8' }),
        now,
        '24h',
      ),
    ).toBe('09:40 · Pixel 8 · via Sync');
  });
});
