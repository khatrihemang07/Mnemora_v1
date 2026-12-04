import { beforeEach, describe, expect, it } from 'vitest';
import { openJournalLink, parseJournalLink } from './deep-link';
import { launcher } from './launcher.svelte';

beforeEach(() => {
  launcher.reveal = null;
});

describe('parseJournalLink', () => {
  it('reads a Page and an Entry', () => {
    expect(parseJournalLink(new URL('mnemora://journal?date=2026-12-03&entry=e%231'))).toEqual({
      date: '2026-12-03',
      entry: 'e#1',
    });
  });

  it('leaves out what is missing or not a date', () => {
    expect(parseJournalLink(new URL('mnemora://journal'))).toEqual({ date: null, entry: null });
    expect(parseJournalLink(new URL('mnemora://journal?date=yesterday&entry='))).toEqual({
      date: null,
      entry: null,
    });
  });
});

describe('openJournalLink', () => {
  it('asks the Journal to show the Entry on its Page and goes to /journal', () => {
    expect(openJournalLink(new URL('mnemora://journal?date=2026-12-03&entry=e1'))).toBe('/journal');
    expect(launcher.reveal).toEqual({ date: '2026-12-03', entry: 'e1' });
  });

  it('asks for the Page alone when no Entry is named', () => {
    openJournalLink(new URL('mnemora://journal?date=2026-12-03'));
    expect(launcher.reveal).toEqual({ date: '2026-12-03', entry: null });
  });

  it('only opens the Journal when there is no valid date', () => {
    expect(openJournalLink(new URL('mnemora://journal?entry=e1'))).toBe('/journal');
    expect(launcher.reveal).toBeNull();
  });
});
