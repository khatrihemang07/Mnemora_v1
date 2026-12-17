import { describe, expect, it } from 'vitest';
import { formatOrigin, parseOrigin, reflectionOrigin, soFarOrigin } from './origin';

describe('origin', () => {
  it('writes the strings Rust writes', () => {
    expect(formatOrigin({ type: 'run', conversation: 'c1', run: 'q1' })).toBe('run/c1/q1');
    expect(formatOrigin(reflectionOrigin('week', '2026-12-14'))).toBe('reflection/week/2026-12-14');
    expect(formatOrigin(soFarOrigin('day', '2026-12-16', '14:05'))).toBe(
      'sofar/day/2026-12-16@14:05',
    );
    expect(formatOrigin({ type: 'so_far', period: 'month', start: '2026-12-01', at: null })).toBe(
      'sofar/month/2026-12-01',
    );
  });

  it('reads what it writes, and a time after a slash from an older build', () => {
    for (const origin of [
      { type: 'run', conversation: 'c1', run: 'q1' },
      reflectionOrigin('week', '2026-12-14'),
      soFarOrigin('day', '2026-12-16', '14:05'),
      { type: 'so_far', period: 'month', start: '2026-12-01', at: null },
    ] as const) {
      expect(parseOrigin(formatOrigin(origin))).toEqual(origin);
    }
    expect(parseOrigin('sofar/day/2026-12-16/14:05')).toEqual(
      soFarOrigin('day', '2026-12-16', '14:05'),
    );
  });

  it('does not read what is not an origin', () => {
    for (const text of [
      null,
      '',
      'run/c1',
      'reflection/year/2026-01-01',
      'reflection/day/soon',
      'x/y/z',
    ]) {
      expect(parseOrigin(text)).toBeNull();
    }
  });
});
