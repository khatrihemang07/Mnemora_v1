import { describe, expect, it } from 'vitest';
import { sidebarWalk, walkNeighbour } from './sidebar-walk';

const e = (id: string, placement?: string) => ({ id, manifest: { nav: { placement } } });
const entries = [e('home'), e('journal'), e('settings', 'bottom'), e('todo'), e('sync', 'bottom')];

describe('sidebarWalk', () => {
  it('lists the main group then the bottom group, each in its order', () => {
    expect(sidebarWalk(entries).map((x) => x.id)).toEqual([
      'home',
      'journal',
      'todo',
      'settings',
      'sync',
    ]);
  });

  it('has only the enabled Modules it is given', () => {
    expect(sidebarWalk([e('home'), e('settings', 'bottom')]).map((x) => x.id)).toEqual([
      'home',
      'settings',
    ]);
  });
});

describe('walkNeighbour', () => {
  const walk = sidebarWalk(entries);
  it('is the entry below for 1 and above for -1', () => {
    expect(walkNeighbour(walk, 'journal', 1)?.id).toBe('todo');
    expect(walkNeighbour(walk, 'journal', -1)?.id).toBe('home');
  });
  it('is undefined past either end and for an unknown id', () => {
    expect(walkNeighbour(walk, 'home', -1)).toBeUndefined();
    expect(walkNeighbour(walk, 'sync', 1)).toBeUndefined();
    expect(walkNeighbour(walk, undefined, 1)).toBeUndefined();
  });
});
