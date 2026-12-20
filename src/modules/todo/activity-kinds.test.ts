import { describe, expect, it } from 'vitest';
import { todoActivityKinds } from './activity-kinds';

describe('todoActivityKinds', () => {
  it('has a glyph for the Sub-task rows Rust writes', () => {
    expect(todoActivityKinds.subtask_added).toBeDefined();
    expect(todoActivityKinds.subtask_moved).toBeDefined();
  });
});
