import { describe, expect, it } from 'vitest';
import {
  boxSave,
  commentsSummary,
  editDecision,
  focusLeftBox,
  followStored,
  titleEdgeKey,
} from './task-edit-view';

const stored = { title: 'Pay rent', notes: 'Bank details\n' };

describe('editDecision', () => {
  it('is clean when nothing was typed: leaving just leaves', () => {
    expect(editDecision(stored, stored)).toEqual({
      titleChanged: false,
      notesChanged: false,
      dirty: false,
      savable: false,
    });
  });

  it('compares exactly: no trimming or normalising of what was stored', () => {
    const odd = { title: ' Pay rent ', notes: '\n\nA  \n' };
    expect(editDecision(odd, odd).dirty).toBe(false);
    expect(editDecision({ ...odd, notes: odd.notes.trim() }, odd).notesChanged).toBe(true);
  });

  it('saves a changed title, a changed note, or both', () => {
    expect(editDecision({ ...stored, title: 'Pay rent today' }, stored)).toMatchObject({
      titleChanged: true,
      notesChanged: false,
      dirty: true,
      savable: true,
    });
    expect(editDecision({ ...stored, notes: '' }, stored)).toMatchObject({
      notesChanged: true,
      savable: true,
    });
    expect(editDecision({ title: 'x', notes: 'y' }, stored).savable).toBe(true);
  });

  it('cannot save a blank title or one over 500 characters, but is still dirty', () => {
    expect(editDecision({ ...stored, title: '   ' }, stored)).toMatchObject({
      dirty: true,
      savable: false,
    });
    expect(editDecision({ ...stored, title: 'a'.repeat(501) }, stored)).toMatchObject({
      dirty: true,
      savable: false,
    });
    expect(editDecision({ ...stored, title: 'a'.repeat(500) }, stored).savable).toBe(true);
  });
});

describe('boxSave', () => {
  const stored = { title: 'Pay rent', notes: 'From the joint account' };
  const save = (draft: Partial<typeof stored>) =>
    boxSave(editDecision({ ...stored, ...draft }, stored));

  it('only closes the box when nothing changed', () => {
    expect(save({})).toBe('close');
  });

  it('saves a change of either field', () => {
    expect(save({ title: 'Pay the rent' })).toBe('save');
    expect(save({ notes: '' })).toBe('save');
  });

  it('keeps the box open on a title that cannot be saved', () => {
    expect(save({ title: '  ' })).toBe('blocked');
  });
});

describe('focusLeftBox', () => {
  const at = { inBox: false, inMenu: false, inOtherDialog: false, onScrim: false };

  it('is left once focus is somewhere else in the Task', () => {
    expect(focusLeftBox(at)).toBe(true);
  });

  it('is not left for its own fields, a menu or a dialog opened over the Task', () => {
    expect(focusLeftBox({ ...at, inBox: true })).toBe(false);
    expect(focusLeftBox({ ...at, inMenu: true })).toBe(false);
    expect(focusLeftBox({ ...at, inOtherDialog: true })).toBe(false);
  });
});

describe('focusLeftBox and the scrim', () => {
  // The modal's own close asks about the changes; a second question from the box would leave it open.
  it('leaves a press on the scrim to the modal', () => {
    const at = { inBox: false, inMenu: false, inOtherDialog: false, onScrim: true };
    expect(focusLeftBox(at)).toBe(false);
  });
});

describe('commentsSummary', () => {
  const c = (id: string, created_at: number) => ({ id, created_at });

  it('is empty without comments', () => {
    expect(commentsSummary([])).toEqual({ count: 0, newest: null, showAll: false });
  });

  it('picks the newest by time, whatever the order', () => {
    const got = commentsSummary([c('b', 20), c('c', 30), c('a', 10)]);
    expect(got.newest?.id).toBe('c');
    expect(got).toMatchObject({ count: 3, showAll: true });
  });

  it('breaks a tie with the later one, and offers no "Show all" for a single comment', () => {
    expect(commentsSummary([c('a', 5), c('b', 5)]).newest?.id).toBe('b');
    expect(commentsSummary([c('a', 5)])).toMatchObject({ count: 1, showAll: false });
  });
});

describe('editDecision against what the box opened on', () => {
  const base = { title: 'Pay rent', notes: 'Old' };

  it('does not read an untouched field as changed when a newer one arrived', () => {
    const stored = { title: 'Pay the rent', notes: 'New' };
    expect(editDecision(base, stored, base)).toMatchObject({ dirty: false });
  });

  it('saves only the field the user changed', () => {
    const stored = { title: 'Pay rent', notes: 'New' };
    const draft = { title: 'Pay rent today', notes: 'Old' };
    expect(editDecision(draft, stored, base)).toMatchObject({
      titleChanged: true,
      notesChanged: false,
    });
  });

  it('keeps the user’s text when both sides changed one field', () => {
    const stored = { title: 'Pay rent', notes: 'Theirs' };
    expect(editDecision({ ...base, notes: 'Mine' }, stored, base).notesChanged).toBe(true);
  });

  it('has nothing to save when both sides made the same change', () => {
    const stored = { title: 'Pay rent', notes: 'Same' };
    expect(editDecision({ ...base, notes: 'Same' }, stored, base).dirty).toBe(false);
  });
});

describe('followStored', () => {
  const base = { title: 'Pay rent', notes: 'Old' };

  it('moves an untouched field to the newest stored value', () => {
    const stored = { title: 'Pay the rent', notes: 'New' };
    expect(followStored(base, base, stored)).toEqual({ draft: stored, base: stored });
  });

  it('leaves a field the user changed, and what it was changed from', () => {
    const draft = { title: 'Pay rent today', notes: 'Old' };
    const stored = { title: 'Pay the rent', notes: 'New' };
    expect(followStored(draft, base, stored)).toEqual({
      draft: { title: 'Pay rent today', notes: 'New' },
      base: { title: 'Pay rent', notes: 'New' },
    });
  });
});

describe('titleEdgeKey', () => {
  const key = (name: string, over: Partial<KeyboardEvent> = {}) =>
    ({
      key: name,
      shiftKey: false,
      metaKey: false,
      ctrlKey: false,
      altKey: false,
      ...over,
    }) as KeyboardEvent;
  const caret = {
    selectionStart: 4,
    selectionEnd: 4,
    selectionDirection: 'none' as const,
    length: 10,
  };

  // Chromium and WebKit on a Mac scroll the modal for these and leave the caret where it was.
  it('takes Home and End to the ends of the title', () => {
    expect(titleEdgeKey(key('Home'), caret)).toEqual([0, 0, 'none']);
    expect(titleEdgeKey(key('End'), caret)).toEqual([10, 10, 'none']);
  });

  it('extends the selection with Shift, from where it started', () => {
    expect(titleEdgeKey(key('End', { shiftKey: true }), caret)).toEqual([4, 10, 'forward']);
    const selected = { ...caret, selectionEnd: 7, selectionDirection: 'forward' as const };
    expect(titleEdgeKey(key('Home', { shiftKey: true }), selected)).toEqual([0, 4, 'backward']);
  });

  it('leaves other keys alone', () => {
    expect(titleEdgeKey(key('a'), caret)).toBeNull();
    expect(titleEdgeKey(key('End', { metaKey: true }), caret)).toBeNull();
  });
});
