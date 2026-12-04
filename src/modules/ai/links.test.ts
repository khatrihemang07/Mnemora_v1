import { describe, expect, it } from 'vitest';
import { aiLinkPath } from './links';

describe('aiLinkPath', () => {
  it('opens the Conversation a link names', () => {
    expect(aiLinkPath(new URL('mnemora://ai?conversation=c-1'))).toBe('/ai?conversation=c-1');
  });

  it('opens the AI page for a link that names none', () => {
    expect(aiLinkPath(new URL('mnemora://ai'))).toBe('/ai');
  });
});
