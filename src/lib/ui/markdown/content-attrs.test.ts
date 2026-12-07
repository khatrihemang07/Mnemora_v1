import { describe, expect, it } from 'vitest';
import { contentAttrs } from './editor-core';

describe('contentAttrs', () => {
  const base = { label: 'Entry', spellcheck: true, bare: false };

  it('leaves keyboard autocorrect and suggestions on', () => {
    const a = contentAttrs(base);
    expect(a.autocorrect).toBe('on');
    expect(a.writingsuggestions).toBe('true');
    expect(a.autocapitalize).toBe('sentences');
    expect(a['aria-label']).toBe('Entry');
  });

  it('spellcheck follows the option', () => {
    expect(contentAttrs(base).spellcheck).toBe('true');
    expect(contentAttrs({ ...base, spellcheck: false }).spellcheck).toBe('false');
  });

  it('marks data-bare only when bare', () => {
    expect(contentAttrs(base)).not.toHaveProperty('data-bare');
    expect(contentAttrs({ ...base, bare: true })['data-bare']).toBe('true');
  });
});
