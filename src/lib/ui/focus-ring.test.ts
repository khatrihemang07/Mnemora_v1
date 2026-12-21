import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';

const css = readFileSync('src/app.css', 'utf8');
const sheet = readFileSync('src/modules/todo/CommentsSheet.svelte', 'utf8');

describe('focus ring', () => {
  it('draws no halo on text fields on a touch screen', () => {
    const block = css.match(/@media \(pointer: coarse\) \{([\s\S]*?)\n\}/);
    expect(block?.[1]).toContain('textarea:focus-visible');
    expect(block?.[1]).toContain('outline: none');
  });

  it('keeps the Comment composer field bare inside its own focus frame', () => {
    expect(sheet).toMatch(/<AutoTextarea[^>]*\bdata-bare\b/);
    expect(sheet).toContain('focus-within:shadow');
  });
});
