import { describe, expect, it } from 'vitest';
import { countLabel } from './count-label';

describe('countLabel', () => {
  it('uses the singular for exactly one', () => {
    expect(countLabel(1, 'task')).toBe('1 task');
    expect(countLabel(0, 'task')).toBe('0 tasks');
    expect(countLabel(13, 'change')).toBe('13 changes');
  });
  it('takes an irregular plural', () => {
    expect(countLabel(2, 'entry', 'entries')).toBe('2 entries');
  });
});
