import { describe, expect, it } from 'vitest';
import type { ActivityRowView } from '../ipc/bindings';
import { newestOwn, pickUndo, redoStillValid, sessionKeyAction, undoneWhat } from './session-undo';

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
  it('names the change and the item', () => {
    expect(undoneWhat(row())).toBe('Moved to Mon “Buy milk”');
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
