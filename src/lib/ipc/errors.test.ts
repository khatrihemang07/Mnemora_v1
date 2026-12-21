import { describe, expect, it } from 'vitest';
import { isBenignResizeError } from './errors';

describe('isBenignResizeError', () => {
  it('knows the two browser wordings of a late ResizeObserver', () => {
    expect(
      isBenignResizeError('ResizeObserver loop completed with undelivered notifications.'),
    ).toBe(true);
    expect(isBenignResizeError('ResizeObserver loop limit exceeded')).toBe(true);
    expect(isBenignResizeError('Cannot read properties of null')).toBe(false);
  });
});
