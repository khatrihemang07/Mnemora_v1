import { describe, expect, it } from 'vitest';
import { aiLinkPath } from './links';

describe('aiLinkPath', () => {
  it('opens the Conversation a link names', () => {
    expect(aiLinkPath(new URL('mnemora://ai?conversation=c-1'))).toBe('/ai?conversation=c-1');
  });

  it('opens the Reflection a link names', () => {
    expect(aiLinkPath(new URL('mnemora://ai?reflection=reflection:day:2026-12-15'))).toBe(
      '/ai?tab=reflections&reflection=reflection%3Aday%3A2026-12-15',
    );
  });

  it('opens the AI page for a link that names none', () => {
    expect(aiLinkPath(new URL('mnemora://ai'))).toBe('/ai');
  });
});
