import { barHairline } from '../lib/ui/page-header.svelte';

/** A scroller counts for the top bar when it is most of the page's width (not a side panel or a chip strip). */
const WIDE_SHARE = 0.5;

/**
 * Tells `onchange` whether the page has scrolled content under the top bar, for the bar's hairline.
 * It listens to every scroll inside `host` (the page area) and follows the wide scrollers only.
 * Returns the cleanup. Call `reset` when the page changes: a new scroller starts at the top.
 */
export function watchBarScroll(
  host: EventTarget & { clientWidth: number },
  onchange: (scrolled: boolean) => void,
): { stop: () => void; reset: () => void } {
  let last = false;
  const set = (scrolled: boolean) => {
    if (scrolled === last) return;
    last = scrolled;
    onchange(scrolled);
  };
  const onscroll = (e: Event) => {
    const el = e.target as Partial<{ scrollTop: number; clientWidth: number }> | null;
    if (el?.scrollTop === undefined || (el.clientWidth ?? 0) < host.clientWidth * WIDE_SHARE)
      return;
    set(barHairline(el.scrollTop));
  };
  host.addEventListener('scroll', onscroll, { capture: true, passive: true });
  return {
    stop: () => host.removeEventListener('scroll', onscroll, { capture: true }),
    reset: () => set(false),
  };
}
