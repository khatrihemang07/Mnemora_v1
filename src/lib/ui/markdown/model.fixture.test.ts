import { describe, expect, it } from 'vitest';
import fixture from '../../ipc/fixtures/markdown-model.json';
import { parseMarkdown } from './ast';
import { parseInlineMarkdown } from './inline';

// The same cases run against the Rust port in crates/todo/src/markdown.rs.
describe('markdown render model fixture', () => {
  it.each(fixture.blocks)('blocks: $source', ({ source, model }) => {
    expect(parseMarkdown(source)).toEqual(model);
  });
  it.each(fixture.inline)('inline: $source', ({ source, model }) => {
    expect(parseInlineMarkdown(source)).toEqual(model);
  });
});
