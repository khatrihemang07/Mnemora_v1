import { describe, expect, it } from 'vitest';
import type { JournalCommentsContribution, RoutePath } from '../../lib/router';
import { openComment } from './comment-open';

const contribution: JournalCommentsContribution = {
  key: () => [],
  load: async () => [],
  openTask: (id) => `/todo?task=${id}` as RoutePath,
};

describe('openComment', () => {
  it("asks for the Comment's Task to be opened", () => {
    const went: string[] = [];
    expect(openComment((p) => went.push(p), contribution, 't1')).toBe(true);
    expect(went).toEqual(['/todo?task=t1']);
  });
  it('opens nothing while no Module offers Comments', () => {
    const went: string[] = [];
    expect(openComment((p) => went.push(p), null, 't1')).toBe(false);
    expect(went).toEqual([]);
  });
});
