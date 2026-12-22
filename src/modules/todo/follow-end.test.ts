import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { followEnd } from './follow-end';

describe('followEnd', () => {
  let grow = () => {};
  const disconnect = vi.fn();
  beforeEach(() => {
    vi.useFakeTimers();
    disconnect.mockClear();
    vi.stubGlobal(
      'ResizeObserver',
      class {
        constructor(fn: () => void) {
          grow = fn;
        }
        observe() {}
        disconnect = disconnect;
      },
    );
  });
  afterEach(() => {
    vi.useRealTimers();
    vi.unstubAllGlobals();
  });

  const setup = () => {
    const scroller = Object.assign(new EventTarget(), { scrollHeight: 900, scrollTo: vi.fn() });
    const stop = followEnd(scroller, {} as Element, 'auto');
    return { scroller, stop };
  };

  it('keeps the end in view while the row grows', () => {
    const { scroller } = setup();
    grow();
    expect(scroller.scrollTo).toHaveBeenCalledWith({ top: 900, behavior: 'auto' });
  });

  it.each(['wheel', 'touchstart', 'pointerdown', 'keydown'])('lets go on the first %s', (name) => {
    const { scroller } = setup();
    scroller.dispatchEvent(new Event(name));
    expect(disconnect).toHaveBeenCalledTimes(1);
    expect(vi.getTimerCount()).toBe(0);
  });

  it('ends by itself after a second', () => {
    setup();
    vi.advanceTimersByTime(1000);
    expect(disconnect).toHaveBeenCalled();
  });

  it('leaves no observer or timer behind when stopped', () => {
    const { stop } = setup();
    stop();
    expect(disconnect).toHaveBeenCalled();
    expect(vi.getTimerCount()).toBe(0);
  });
});
