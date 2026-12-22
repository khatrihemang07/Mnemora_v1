import { describe, expect, it, vi } from 'vitest';
import { watchBarScroll } from './bar-scroll';

/** A scroller as the event sees it: the page's DOM is not needed for the rule. */
const scroller = (clientWidth: number) => ({ clientWidth, scrollTop: 0 });

function setup() {
  const host = Object.assign(new EventTarget(), { clientWidth: 800 });
  const inner = scroller(800);
  const seen = vi.fn();
  const w = watchBarScroll(host, seen);
  const scrollTo = (el: { scrollTop: number }, top: number) => {
    el.scrollTop = top;
    const event = new Event('scroll');
    Object.defineProperty(event, 'target', { value: el });
    host.dispatchEvent(event);
  };
  return { inner, seen, w, scrollTo };
}

describe('watchBarScroll', () => {
  it('reports scrolled once content has moved under the bar, and back at the top', () => {
    const { inner, seen, scrollTo } = setup();
    scrollTo(inner, 40);
    expect(seen).toHaveBeenLastCalledWith(true);
    scrollTo(inner, 0);
    expect(seen).toHaveBeenLastCalledWith(false);
  });

  it('says nothing twice for the same state', () => {
    const { inner, seen, scrollTo } = setup();
    scrollTo(inner, 40);
    scrollTo(inner, 90);
    expect(seen).toHaveBeenCalledTimes(1);
  });

  it('ignores a narrow scroller such as a side panel', () => {
    const { seen, scrollTo } = setup();
    scrollTo(scroller(200), 300);
    expect(seen).not.toHaveBeenCalled();
  });

  it('reset puts the bar back to no hairline for a page that starts at the top', () => {
    const { inner, seen, scrollTo, w } = setup();
    scrollTo(inner, 40);
    w.reset();
    expect(seen).toHaveBeenLastCalledWith(false);
  });

  it('stops listening', () => {
    const { inner, seen, scrollTo, w } = setup();
    w.stop();
    scrollTo(inner, 40);
    expect(seen).not.toHaveBeenCalled();
  });
});
