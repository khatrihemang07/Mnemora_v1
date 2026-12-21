import { afterEach, describe, expect, it, vi } from 'vitest';
import { createSlideTrack, SETTLE_DURS, slideMs } from './slide-track';

/** A page with the given `--dur` and Reduce motion setting, just enough of the DOM for `slideMs`. */
function page(o: { dur: string; reduce: boolean }) {
  vi.stubGlobal('document', {
    documentElement: { dataset: { reduceMotion: String(o.reduce) } },
  });
  vi.stubGlobal('window', { matchMedia: () => ({ matches: false }) });
  vi.stubGlobal('cancelAnimationFrame', () => {});
  vi.stubGlobal('getComputedStyle', () => ({ getPropertyValue: () => o.dur }));
}

afterEach(() => vi.unstubAllGlobals());

describe('slideMs (what the tab stroke pager settles with)', () => {
  it('takes --dur per step, scaled by what is left of the way', () => {
    page({ dur: '140ms', reduce: false });
    expect(slideMs(SETTLE_DURS)).toBe(280);
    expect(slideMs(1, 0.5)).toBe(70);
  });

  it('is zero under Reduce motion, whatever --dur is', () => {
    page({ dur: '140ms', reduce: true });
    expect(slideMs(SETTLE_DURS)).toBe(0);
    expect(slideMs(1, 0.5)).toBe(0);
  });

  it('is zero when --dur itself is 0', () => {
    page({ dur: '0s', reduce: false });
    expect(slideMs(SETTLE_DURS)).toBe(0);
  });
});

describe('a slide of zero ms (Reduce motion)', () => {
  it('lands at once: no animation, the end transform set', async () => {
    page({ dur: '140ms', reduce: true });
    const el = { style: { transform: '' }, animate: vi.fn() };
    const track = createSlideTrack('x', () => el as unknown as HTMLElement);
    await track.slide(el as unknown as HTMLElement, 0, -300, slideMs(SETTLE_DURS));
    expect(el.animate).not.toHaveBeenCalled();
    expect(el.style.transform).toBe('translate3d(-300px,0,0)');
    expect(track.offset).toBe(-300);
  });
});
