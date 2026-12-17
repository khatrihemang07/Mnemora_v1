import { expect, it } from 'vitest';
import { allowsChanges } from './allow-changes';

it('is on unless turned off', () => {
  expect(allowsChanges(undefined)).toBe(true);
  expect(allowsChanges({ 'ai.allow_changes': true })).toBe(true);
  expect(allowsChanges({ 'ai.allow_changes': false })).toBe(false);
});
