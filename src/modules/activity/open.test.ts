import { describe, expect, it } from 'vitest';
import { openPathOf } from './open';

const row = (module: string, link: string | null, entity = 'x', date: string | null = null) => ({
  link,
  date,
  item: { module, entity, id: 'i' },
});

describe('openPathOf', () => {
  it('follows a row’s own link through the Module’s link handler', () => {
    const path = openPathOf(
      row('todo', 'mnemora://todo?view=all&task=t1'),
      (link): '/todo' | '/' => (link.startsWith('mnemora://todo') ? '/todo' : '/'),
    );
    expect(path).toBe('/todo');
  });

  it('goes to the Module’s page when the row names no place', () => {
    const never = (): '/' => '/';
    expect(openPathOf(row('journal', null), never)).toBe('/journal');
    expect(openPathOf(row('ai', null), never)).toBe('/ai');
    expect(openPathOf(row('settings', null), never)).toBe('/settings');
    expect(openPathOf(row('unknown', null), never)).toBe('/');
  });

  it('takes a Journal Entry to its Page and Entry through the Journal’s link handler', () => {
    const seen: string[] = [];
    const path = openPathOf(row('journal', null, 'entry', '2026-12-03'), (link) => {
      seen.push(link);
      return '/journal';
    });
    expect(path).toBe('/journal');
    expect(seen).toEqual(['mnemora://journal?date=2026-12-03&entry=i']);
  });

  it('opens just the Journal for an Entry with no Page date', () => {
    const never = (): '/' => '/';
    expect(openPathOf(row('journal', null, 'entry', null), never)).toBe('/journal');
  });
});
