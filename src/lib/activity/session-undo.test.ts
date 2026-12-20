import { describe, expect, it } from 'vitest';
import type { ActivityRowView } from '../ipc/bindings';
import {
  keepReading,
  MAX_PAGES,
  newestOwn,
  pickUndo,
  redoStillValid,
  sessionKeyAction,
  undoneWhat,
} from './session-undo';
import { redidText, undidText } from './undo';

const SINCE = 1000;
let seq = 0;
const row = (over: Partial<ActivityRowView> = {}): ActivityRowView =>
  ({
    key: `k${++seq}`,
    label: 'Moved',
    detail: 'to Mon',
    title: 'Buy milk',
    at: 2000,
    this_device: true,
    undoable: true,
    undone: false,
    undoes: null,
    source: null,
    record: { device: 'me', seq },
    ...over,
  }) as ActivityRowView;

describe('pickUndo', () => {
  it('takes the newest change of this device made since the app opened', () => {
    const a = row();
    const b = row();
    expect(pickUndo([b, a], SINCE)).toBe(b);
  });
  it('skips other devices, earlier sessions, the AI, the app, Undo rows, undone and non-undoable rows', () => {
    const rows = [
      row({ this_device: false }),
      row({ at: 500 }),
      row({ source: 'ai' }),
      row({ source: 'automatic' }),
      row({ source: 'undo' }),
      row({ undoes: { device: 'me', seq: 1 } }),
      row({ undone: true }),
      row({ undoable: false }),
    ];
    const mine = row({ source: 'widget' });
    expect(pickUndo([...rows, mine], SINCE)).toBe(mine);
    expect(pickUndo(rows, SINCE)).toBeNull();
  });
});

describe('newestOwn', () => {
  it('is the newest row of this device in this session, whatever made it', () => {
    const ai = row({ source: 'ai' });
    expect(newestOwn([row({ this_device: false }), ai, row()], SINCE)).toEqual(ai.record);
    expect(newestOwn([row({ at: 5 })], SINCE)).toBeNull();
  });
});

describe('redoStillValid', () => {
  it('holds only while nothing newer than our own last Undo or Redo was made', () => {
    expect(redoStillValid({ device: 'me', seq: 4 }, { device: 'me', seq: 4 })).toBe(true);
    expect(redoStillValid({ device: 'me', seq: 5 }, { device: 'me', seq: 4 })).toBe(false);
    expect(redoStillValid(null, { device: 'me', seq: 4 })).toBe(false);
    expect(redoStillValid({ device: 'me', seq: 4 }, null)).toBe(false);
  });
});

describe('undoneWhat', () => {
  it('names the item as the Activity Undo toast does, without its own quotes', () => {
    expect(undoneWhat(row())).toBe('Buy milk');
    expect(undidText(undoneWhat(row({ label: 'Done', detail: '' })))).toBe('Undid “Buy milk”');
    expect(redidText(undoneWhat(row()))).toBe('Redid “Buy milk”');
  });
  it('falls back to the change words when the item has no title', () => {
    expect(undoneWhat(row({ title: ' ' }))).toBe('Moved to Mon');
  });
});

describe('sessionKeyAction', () => {
  const ev = (over: object = {}) => ({
    key: 'z',
    code: 'KeyZ',
    metaKey: true,
    ctrlKey: false,
    altKey: false,
    shiftKey: false,
    ...over,
  });
  const scene = { target: null, overlayOpen: false };
  it('is undo on the primary modifier and redo with Shift', () => {
    expect(sessionKeyAction(ev(), true, scene)).toBe('undo');
    expect(sessionKeyAction(ev({ shiftKey: true, key: 'Z' }), true, scene)).toBe('redo');
    expect(sessionKeyAction(ev({ metaKey: false, ctrlKey: true }), false, scene)).toBe('undo');
  });
  it('ignores the wrong modifier, Alt, repeats, IME, an open overlay and text fields', () => {
    expect(sessionKeyAction(ev({ metaKey: false, ctrlKey: true }), true, scene)).toBeNull();
    expect(sessionKeyAction(ev({ altKey: true }), true, scene)).toBeNull();
    expect(sessionKeyAction(ev({ repeat: true }), true, scene)).toBeNull();
    expect(sessionKeyAction(ev({ isComposing: true }), true, scene)).toBeNull();
    expect(sessionKeyAction(ev(), true, { ...scene, overlayOpen: true })).toBeNull();
    expect(
      sessionKeyAction(ev(), true, { target: { closest: () => ({}) }, overlayOpen: false }),
    ).toBeNull();
  });
});

describe('keepReading', () => {
  it('goes on while the page just read is still from this session', () => {
    expect(keepReading('c', 2000, SINCE, 1)).toBe(true);
    expect(keepReading('c', SINCE, SINCE, 10)).toBe(true);
  });
  it('stops at the end of the log or once rows predate the session', () => {
    expect(keepReading(null, 2000, SINCE, 1)).toBe(false);
    expect(keepReading('c', 999, SINCE, 1)).toBe(false);
  });
  it('reads on past an empty page that has a cursor', () => {
    expect(keepReading('c', undefined, SINCE, 1)).toBe(true);
  });
  it('is not capped at a few pages, only at the safety stop', () => {
    expect(keepReading('c', 2000, SINCE, 4)).toBe(true);
    expect(keepReading('c', 2000, SINCE, MAX_PAGES - 1)).toBe(true);
    expect(keepReading('c', 2000, SINCE, MAX_PAGES)).toBe(false);
  });
});
