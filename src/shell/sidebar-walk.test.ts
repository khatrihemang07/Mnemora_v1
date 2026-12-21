import { describe, expect, it } from 'vitest';
import { sidebarWalk } from './sidebar-walk';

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
