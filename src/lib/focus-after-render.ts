import { tick } from 'svelte';
import { OVERLAY_SELECTOR } from './bare-key';
import { strandedInChrome } from './list-focus';

/** Runs `fn` once Svelte has drawn what changed and the browser has laid it out (tick, then a frame). */
export async function focusAfterRender(fn: () => void): Promise<void> {
  await tick();
  await new Promise<void>((done) => requestAnimationFrame(() => done()));
  fn();
}

/**
 * After a ⌥ jump or walk, focus left on the sidebar link (or on an element the old page took with
 * it) moves to the page, so ↑ and ↓ can enter its list. Focus already inside the page stays, and so
 * does focus in an overlay the key opened (⌥Q's floating Quick add closes when its field blurs).
 */
export function releaseChromeFocus(): Promise<void> {
  return focusAfterRender(() => {
    const active = document.activeElement;
    if (
      active instanceof HTMLElement &&
      strandedInChrome(active, document.body, document.querySelector('main'), OVERLAY_SELECTOR)
    ) {
      active.blur();
    }
  });
}
