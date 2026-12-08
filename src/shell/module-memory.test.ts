import { describe, expect, it } from 'vitest';
import { recordRoute, recordScroll, resumePath, scrollFor } from './module-memory';

describe('recordRoute', () => {
  it('remembers the path a Module was last on', () => {
    expect(recordRoute({}, 'sync', '/sync/log', '', [])).toEqual({ sync: '/sync/log' });
  });

  it('keeps only the parameters the Module asks to resume', () => {
    const kept = recordRoute({}, 'ai', '/ai', 'conversation=c1&q=x', ['conversation']);
    expect(kept).toEqual({ ai: '/ai?conversation=c1' });
  });

  it('never keeps a sheet parameter, so a Task sheet does not come back', () => {
    expect(recordRoute({}, 'todo', '/todo', 'task=t1', [])).toEqual({ todo: '/todo' });
  });

  it('replaces the earlier entry without touching other Modules', () => {
    const before = { todo: '/todo', ai: '/ai?conversation=a' };
    expect(recordRoute(before, 'ai', '/ai', '', ['conversation'])).toEqual({
      todo: '/todo',
      ai: '/ai',
    });
    expect(before.ai).toBe('/ai?conversation=a');
  });

  it('ignores an address no Module owns', () => {
    const before = { todo: '/todo' };
    expect(recordRoute(before, undefined, '/nope', '', [])).toBe(before);
  });
});

describe('resumePath', () => {
  const ok = (p: string) => p.startsWith('/sync') || p === '/todo';

  it('returns the remembered path', () => {
    expect(resumePath({ sync: '/sync/log' }, 'sync', '/sync', ok)).toBe('/sync/log');
  });

  it("falls back to the Module's root with nothing remembered", () => {
    expect(resumePath({}, 'sync', '/sync', ok)).toBe('/sync');
  });

  it('falls back to the root when the remembered path is stale or off', () => {
    expect(resumePath({ ai: '/ai?conversation=a' }, 'ai', '/ai', ok)).toBe('/ai');
    expect(resumePath({ sync: '/sync/conflicts/9' }, 'sync', '/sync', () => false)).toBe('/sync');
  });

  it('judges a path by its pathname, query aside', () => {
    expect(resumePath({ ai: '/ai?conversation=a' }, 'ai', '/ai', (p) => p === '/ai')).toBe(
      '/ai?conversation=a',
    );
  });
});

describe('scroll memory', () => {
  it('returns a position only for the key it was saved under', () => {
    const memory = recordScroll({}, 'todo', 'todo:smart:today', 420);
    expect(scrollFor(memory, 'todo', 'todo:smart:today')).toBe(420);
    expect(scrollFor(memory, 'todo', 'todo:smart:inbox')).toBeNull();
    expect(scrollFor(memory, 'journal', 'todo:smart:today')).toBeNull();
  });

  it('keeps one position per Module, the latest', () => {
    let memory = recordScroll({}, 'todo', 'a', 10);
    memory = recordScroll(memory, 'todo', 'b', 20);
    expect(scrollFor(memory, 'todo', 'a')).toBeNull();
    expect(scrollFor(memory, 'todo', 'b')).toBe(20);
  });
});
