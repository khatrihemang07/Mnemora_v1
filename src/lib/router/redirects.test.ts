import { describe, expect, it } from 'vitest';
import { redirectedPath } from './redirects';

describe('redirectedPath', () => {
  it("sends Sync's old Activity address to the Sync log", () => {
    expect(redirectedPath('/sync/activity')).toBe('/sync/log');
  });

  it('keeps the query', () => {
    expect(redirectedPath('/sync/activity?paired=2')).toBe('/sync/log?paired=2');
  });

  it('sends the old Reflections tab to the Reflections page, on the Reflection it named', () => {
    expect(redirectedPath('/ai?tab=reflections')).toBe('/ai/reflections');
    expect(redirectedPath('/ai?tab=reflections&reflection=day:2026-12-10')).toBe(
      '/ai/reflections?kind=day&date=2026-12-10',
    );
    expect(redirectedPath('/ai?tab=reflections&reflection=reflection:week:2026-12-07')).toBe(
      '/ai/reflections?kind=week&date=2026-12-07',
    );
    expect(redirectedPath('/ai?tab=reflections&reflection=nonsense')).toBe('/ai/reflections');
  });

  it('leaves the AI page itself and its other queries alone', () => {
    expect(redirectedPath('/ai')).toBeNull();
    expect(redirectedPath('/ai?conversation=c-1')).toBeNull();
    expect(redirectedPath('/ai?tab=other')).toBeNull();
  });

  it('leaves every other address alone, the new Activity page included', () => {
    for (const path of [
      '/activity',
      '/sync',
      '/sync/log',
      '/sync/conflicts',
      '/sync/activity/x',
      '/',
    ]) {
      expect(redirectedPath(path)).toBeNull();
    }
  });
});
