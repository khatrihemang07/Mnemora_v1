import { describe, expect, it } from 'vitest';
import { keep, loadKept } from './mock-persist';

const fake = () => {
  const data = new Map<string, string>();
  return {
    getItem: (k: string) => data.get(k) ?? null,
    setItem: (k: string, v: string) => void data.set(k, v),
  };
};

describe('kept settings', () => {
  it('brings back the filters and the explainer after a reload', () => {
    const storage = fake();
    keep(storage, {
      'core.activity_filters': '{"module":"todo"}',
      'core.activity_explainer_seen': true,
      'core.theme': 'dark',
    });
    expect(loadKept(storage)).toEqual({
      'core.activity_filters': '{"module":"todo"}',
      'core.activity_explainer_seen': true,
    });
  });

  it('keeps the Module toggles and the AI switches over a reload', () => {
    const storage = fake();
    keep(storage, {
      'core.enabled_optional_modules': ['ai'],
      'core.disabled_modules': [],
      'ai.allow_changes': false,
    });
    expect(loadKept(storage)).toEqual({
      'core.enabled_optional_modules': ['ai'],
      'core.disabled_modules': [],
      'ai.allow_changes': false,
    });
  });

  it('starts empty when nothing or something unreadable was kept', () => {
    expect(loadKept(fake())).toEqual({});
    expect(loadKept({ getItem: () => '{nope' })).toEqual({});
    expect(loadKept({ getItem: () => '[1]' })).toEqual({});
  });

  it('survives a storage that refuses to write', () => {
    expect(() =>
      keep(
        {
          setItem: () => {
            throw new Error('full');
          },
        },
        { 'core.activity_filters': '' },
      ),
    ).not.toThrow();
  });
});
