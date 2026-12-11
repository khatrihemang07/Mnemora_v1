import { describe, expect, it } from 'vitest';
import { commentsSummary, editDecision } from './task-edit-view';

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
