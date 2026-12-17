import { describe, expect, it } from 'vitest';
import { aiLinkPath, reflectionPath, reflectionsSettingsPath } from './links';

describe('aiLinkPath', () => {
  it('opens the Conversation a link names', () => {
    expect(aiLinkPath(new URL('mnemora://ai?conversation=c-1'))).toBe('/ai?conversation=c-1');
  });

  it('opens the Reflection a link names', () => {
    expect(aiLinkPath(new URL('mnemora://ai?reflection=reflection:day:2026-12-15'))).toBe(
      '/ai/reflections?kind=day&date=2026-12-15',
    );
  });

  it('opens the Reflections page for an old link that also names the tab', () => {
    expect(
      aiLinkPath(new URL('mnemora://ai?tab=reflections&reflection=reflection:month:2026-11-01')),
    ).toBe('/ai/reflections?kind=month&date=2026-11-01');
  });

  it('opens a Week or a Month on its own kind', () => {
    expect(aiLinkPath(new URL('mnemora://ai?reflection=reflection:week:2026-12-07'))).toBe(
      '/ai/reflections?kind=week&date=2026-12-07',
    );
  });

  it('opens the Reflections page for a Reflection id that is not one', () => {
    expect(aiLinkPath(new URL('mnemora://ai?reflection=nonsense'))).toBe('/ai/reflections');
  });

  it('opens the AI page for a link that names none', () => {
    expect(aiLinkPath(new URL('mnemora://ai'))).toBe('/ai');
  });
});

describe('the link to the Reflections switch in Settings', () => {
  it('names the AI section and the Reflections card', () => {
    const url = new URL(reflectionsSettingsPath, 'http://x');
    expect(url.pathname).toBe('/settings');
    expect(url.searchParams.get('section')).toBe('module-ai');
    expect(url.searchParams.get('focus')).toBe('reflections');
  });
});

describe('reflectionPath', () => {
  it('names the kind and the date of a Reflection id', () => {
    expect(reflectionPath('reflection:month:2026-11-01')).toBe(
      '/ai/reflections?kind=month&date=2026-11-01',
    );
  });
});
