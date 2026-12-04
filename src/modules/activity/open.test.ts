import { describe, expect, it } from 'vitest';
import { openPathOf } from './open';

const row = (module: string, link: string | null) => ({
  link,
  item: { module, entity: 'x', id: 'i' },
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
});
