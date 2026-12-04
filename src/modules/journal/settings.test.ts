import { describe, expect, it } from 'vitest';
import { readJournal } from './settings';

describe('readJournal', () => {
  it('uses the defaults when nothing is saved', () => {
    expect(readJournal()).toEqual({ pageSummary: true });
  });
  it('reads saved values', () => {
    expect(readJournal({ 'journal.page_summary': false })).toEqual({ pageSummary: false });
  });
});
