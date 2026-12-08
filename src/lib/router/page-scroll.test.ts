import { describe, expect, it } from 'vitest';
import { createRestore } from './page-scroll';

/** A scroller whose content is `max` tall: writes clamp to it, like the browser. */
function scroller(max: number) {
  let top = 0;
  const el = {
    isConnected: true,
    max,
    get scrollTop() {
      return top;
    },
    set scrollTop(v: number) {
      top = Math.min(v, el.max);
    },
  };
  return el;
}

describe('createRestore', () => {
  it('is done once the saved position is reached', () => {
    const el = scroller(1000);
    expect(createRestore(el, 400, 30)()).toBe('done');
    expect(el.scrollTop).toBe(400);
  });

  it('keeps trying while the content is too short, then gives up', () => {
    const el = scroller(100);
    const step = createRestore(el, 400, 3);
    expect(step()).toBe('again');
    expect(step()).toBe('again');
    expect(step()).toBe('done');
  });

  it('reaches the position when the content arrives later', () => {
    const el = scroller(100);
    const step = createRestore(el, 400, 30);
    expect(step()).toBe('again');
    el.max = 1000;
    expect(step()).toBe('done');
    expect(el.scrollTop).toBe(400);
  });

  it('lets the page land itself: an interruption ends the restore', () => {
    const el = scroller(100);
    let landed = false;
    const step = createRestore(el, 400, 30, () => landed);
    expect(step()).toBe('again');
    el.scrollTop = 40; // the page's own landing
    landed = true;
    el.max = 1000;
    expect(step()).toBe('abandoned');
    expect(el.scrollTop).toBe(40);
  });

  it('keeps going when the list re-anchors the scroll position by itself', () => {
    const el = scroller(100);
    const step = createRestore(el, 400, 30, () => false);
    expect(step()).toBe('again');
    el.scrollTop = 60; // a prepend or a measure moved it; nobody landed
    el.max = 1000;
    expect(step()).toBe('done');
    expect(el.scrollTop).toBe(400);
  });

  it('gives up for a scroller that left the page', () => {
    const el = scroller(100);
    const step = createRestore(el, 400, 30);
    step();
    el.isConnected = false;
    expect(step()).toBe('abandoned');
  });
});
