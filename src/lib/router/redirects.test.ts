import { describe, expect, it } from 'vitest';
import { redirectedPath } from './redirects';

describe('redirectedPath', () => {
  it("sends Sync's old Activity address to the Sync log", () => {
    expect(redirectedPath('/sync/activity')).toBe('/sync/log');
  });

  it('keeps the query', () => {
    expect(redirectedPath('/sync/activity?paired=2')).toBe('/sync/log?paired=2');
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
