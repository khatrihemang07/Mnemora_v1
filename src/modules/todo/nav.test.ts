import { beforeEach, describe, expect, it } from 'vitest';
import { todoNav } from './nav.svelte';
import { DEFAULT_VIEW, listView, smartView } from './views';

beforeEach(() => {
  todoNav.go(DEFAULT_VIEW);
});

describe('todoNav origin', () => {
  it('opening a List from Upcoming remembers Upcoming, and back returns to it', () => {
    todoNav.go(smartView('upcoming'));
    todoNav.openFromHere(listView('L1'));
    expect(todoNav.view).toEqual(listView('L1'));
    expect(todoNav.origin).toEqual(smartView('upcoming'));
    expect(todoNav.back()).toBe(true);
    expect(todoNav.view).toEqual(smartView('upcoming'));
    expect(todoNav.origin).toBeNull();
  });

  it('opening the view you are already on sets no origin', () => {
    todoNav.openFromHere(smartView('today'));
    expect(todoNav.origin).toBeNull();
  });

  it('any other navigation drops the origin', () => {
    todoNav.openFromHere(smartView('inbox'));
    todoNav.go(smartView('all'));
    expect(todoNav.origin).toBeNull();
    expect(todoNav.back()).toBe(false);
    expect(todoNav.view).toEqual(smartView('all'));
  });

  it('keeps the first origin when it hops on from the page it opened', () => {
    todoNav.openFromHere(smartView('inbox'));
    todoNav.openFromHere(listView('L2'));
    expect(todoNav.origin).toEqual(smartView('today'));
  });

  it('home() clears the origin', () => {
    todoNav.openFromHere(smartView('inbox'));
    todoNav.home();
    expect(todoNav.origin).toBeNull();
  });

  it('names the way back by the view it returns to', () => {
    expect(todoNav.backControl).toBeUndefined();
    todoNav.go(smartView('upcoming'));
    todoNav.openFromHere(smartView('inbox'));
    expect(todoNav.backControl?.label).toBe('Back to Upcoming');
    todoNav.backControl?.onclick();
    expect(todoNav.view).toEqual(smartView('upcoming'));
  });

  it('opening the origin itself is plain navigation, with no way back to where you are', () => {
    todoNav.openFromHere(smartView('inbox'));
    todoNav.openFromHere(smartView('today'));
    expect(todoNav.view).toEqual(smartView('today'));
    expect(todoNav.origin).toBeNull();
  });
});
