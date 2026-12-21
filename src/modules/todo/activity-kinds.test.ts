import { describe, expect, it } from 'vitest';
import { todoActivityKinds } from './activity-kinds';

describe('todoActivityKinds', () => {
  it('has a glyph for the Attachment rows Rust writes', () => {
    expect(todoActivityKinds.attached).toBeDefined();
    expect(todoActivityKinds.attachment_removed).toBeDefined();
  });

  it('has a glyph for the Sub-task rows Rust writes', () => {
    expect(todoActivityKinds.subtask_added).toBeDefined();
    expect(todoActivityKinds.subtask_moved).toBeDefined();
  });
});
