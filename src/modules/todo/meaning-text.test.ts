import { describe, expect, it } from 'vitest';
import { type MeaningContext, meaningText } from './meaning-text';

const REPEAT = '{"freq":"month","every":1,"days":null,"mode":"fixed"}';

const cx: MeaningContext = {
  today: '2026-10-21',
  timeFormat: '24h',
  listName: (id) => (id === 'l-home' ? 'Home' : null),
};

describe('meanings', () => {
  it('says each kind in the user terms', () => {
    expect(meaningText('date', '2026-10-23', cx)).toBe('Fri 23 Oct');
    expect(meaningText('date', '2027-01-02', cx)).toBe('Sat 2 Jan 2027');
    expect(meaningText('time', '21:30', cx)).toBe('21:30');
    expect(meaningText('time', '21:30', { ...cx, timeFormat: '12h' })).toBe('9:30 PM');
    expect(meaningText('prio', '2', cx)).toBe('P2');
    expect(meaningText('repeat', REPEAT, cx)).toBe('Every month');
    expect(meaningText('list', 'l-home', cx)).toBe('Home');
    expect(meaningText('list', 'l-gone', cx)).toBe('a List that is gone');
  });
});
