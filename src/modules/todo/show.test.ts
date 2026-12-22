import { describe, expect, it, vi } from 'vitest';
import type { ModuleContext } from '../../lib/router';

const seen = vi.hoisted(() => [] as string[]);
vi.mock('./nav.svelte', () => ({ todoNav: { go: () => seen.push('view') } }));
vi.mock('./task-sheet.svelte', () => ({
  taskSheet: {
    open: (id: string) => seen.push(`open ${id}`),
    leaveFor: (go: () => void) => {
      seen.push('leave');
      go();
    },
  },
}));

import { showList, showTask } from './show';

const ctx = (onTodo: boolean) =>
  ({
    isActive: () => onTodo,
    navigate: (path: string) => void seen.push(path),
  }) as unknown as ModuleContext;

describe('showing what a toast or the palette names', () => {
  it('leaves the Task modal before showing a List, and goes to Todo from elsewhere', () => {
    seen.length = 0;
    showList(ctx(false), { kind: 'smart', id: 'inbox' });
    expect(seen).toEqual(['leave', 'view', '/todo']);
  });

  it('opens a Task here, or through its address from another page', () => {
    seen.length = 0;
    showTask(ctx(true), 'a');
    showTask(ctx(false), 'a b');
    expect(seen).toEqual(['open a', '/todo?task=a%20b']);
  });
});
