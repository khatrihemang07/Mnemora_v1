import type { Component } from 'svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { cachedPage, loadPage, matchRoute, registerRoutes } from './page-cache';

const comp = () => (() => {}) as unknown as Component;

describe('matchRoute', () => {
  beforeEach(() => {
    const loader = async () => ({ default: comp() });
    registerRoutes({
      '/': loader,
      '/sync': loader,
      '/sync/conflicts': loader,
      '/sync/conflicts/:id': loader,
      '/sync/:any/new': loader,
      '/todo': loader,
    });
  });

  it('matches static paths, the root included', () => {
    expect(matchRoute('/')).toEqual({ path: '/', params: {} });
    expect(matchRoute('/sync/conflicts')).toEqual({ path: '/sync/conflicts', params: {} });
  });

  it('matches a :param and decodes it', () => {
    expect(matchRoute('/sync/conflicts/a%20b')).toEqual({
      path: '/sync/conflicts/:id',
      params: { id: 'a b' },
    });
  });

  it('prefers the route with more static segments', () => {
    expect(matchRoute('/sync/conflicts/new')?.path).toBe('/sync/conflicts/:id');
    expect(matchRoute('/sync/x/new')?.path).toBe('/sync/:any/new');
    expect(matchRoute('/sync/conflicts')?.path).toBe('/sync/conflicts');
  });

  it('ignores a trailing slash and case in static segments', () => {
    expect(matchRoute('/todo/')?.path).toBe('/todo');
    expect(matchRoute('/Todo')?.path).toBe('/todo');
  });

  it('returns null for an unknown path', () => {
    expect(matchRoute('/nope')).toBeNull();
    expect(matchRoute('/todo/extra')).toBeNull();
  });
});

describe('loadPage', () => {
  it('loads a page once, however often it is asked', async () => {
    const Todo = comp();
    const loader = vi.fn(async () => ({ default: Todo }));
    registerRoutes({ '/todo': loader });
    expect(cachedPage('/todo')).toBeNull();
    const [a, b] = await Promise.all([loadPage('/todo'), loadPage('/todo')]);
    expect(a).toBe(Todo);
    expect(b).toBe(Todo);
    expect(await loadPage('/todo')).toBe(Todo);
    expect(loader).toHaveBeenCalledTimes(1);
    expect(cachedPage('/todo')).toBe(Todo);
  });

  it('shares one component between addresses of one route', async () => {
    const Compare = comp();
    registerRoutes({ '/c/:id': async () => ({ default: Compare }) });
    await loadPage('/c/1');
    expect(cachedPage('/c/2')).toBe(Compare);
  });

  it('resolves null for an unknown path and for a loader that fails, and retries the latter', async () => {
    const Page = comp();
    let fail = true;
    registerRoutes({
      '/x': async () => {
        if (fail) throw new Error('chunk');
        return { default: Page };
      },
    });
    expect(await loadPage('/nope')).toBeNull();
    expect(await loadPage('/x')).toBeNull();
    fail = false;
    expect(await loadPage('/x')).toBe(Page);
  });

  it('forgets cached pages when the table is registered again', async () => {
    registerRoutes({ '/a': async () => ({ default: comp() }) });
    await loadPage('/a');
    registerRoutes({ '/a': async () => ({ default: comp() }) });
    expect(cachedPage('/a')).toBeNull();
  });
});
