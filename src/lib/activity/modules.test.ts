import { beforeEach, describe, expect, it, vi } from 'vitest';
import type { ItemRef } from '../ipc/bindings';
import { kindIcon, moduleIcon } from './kind-icons';
import { moduleName, provideActivityModules, restorerOf } from './modules';

const icon = (name: string) => (() => name) as never;
const item = (module: string, entity: string): ItemRef => ({ module, entity, id: 'x' });

describe('what Activity learns about a Module from its manifest', () => {
  const run = vi.fn(async () => {});
  beforeEach(() => {
    run.mockClear();
    provideActivityModules([
      {
        id: 'todo',
        name: 'Todo',
        accentVar: '--hue-todo',
        icon: icon('todo'),
        activityKinds: { done: icon('check') },
        activityRestore: { entities: ['task'], run },
      },
      {
        id: 'sync',
        name: 'Sync',
        accentVar: '--hue-sync',
        icon: icon('sync'),
        activityKinds: { conflict: icon('merge') },
      },
    ]);
  });

  it('names a Module as its manifest does, and capitalises one it does not know', () => {
    expect(moduleName('todo')).toBe('Todo');
    expect(moduleName('notes')).toBe('Notes');
  });

  it('draws a kind with the icon its own Module declared', () => {
    expect(kindIcon('todo', 'done')).toBe(kindIcon('todo', 'done'));
    expect((kindIcon('todo', 'done') as unknown as () => string)()).toBe('check');
  });

  it('finds a kind another Module declares (Sync’s Conflict on a Todo row)', () => {
    expect((kindIcon('todo', 'conflict') as unknown as () => string)()).toBe('merge');
  });

  it('falls back to one generic icon for a kind nobody declared', () => {
    expect(kindIcon('todo', 'mystery')).toBe(kindIcon('nowhere', 'other'));
  });

  it('draws a Module’s tile with its manifest icon', () => {
    expect((moduleIcon('todo') as unknown as () => string)()).toBe('todo');
  });

  it('offers Restore only for an entity the owning Module can restore, and runs its action', async () => {
    expect(restorerOf(item('todo', 'list'))).toBeNull();
    expect(restorerOf(item('sync', 'task'))).toBeNull();
    const restore = restorerOf(item('todo', 'task'));
    expect(restore).not.toBeNull();
    await restore?.();
    expect(run).toHaveBeenCalledWith(item('todo', 'task'));
  });
});
