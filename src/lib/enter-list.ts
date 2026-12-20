import { overlayOpenIn } from './bare-key';
import { enterListKey, nothingFocused } from './list-focus';
import { viewport } from './viewport.svelte';

/**
 * Which way ↑ or ↓ enters the page's list for the key event `e` (null: it does not). A page calls
 * this from its window key handler and lands on its own landing item when it answers; the rules
 * are `enterListKey` in `list-focus.ts`.
 */
export const enteringList = (e: KeyboardEvent): 'up' | 'down' | null =>
  // Cheap checks first: this runs on every key press.
  e.key !== 'ArrowUp' && e.key !== 'ArrowDown'
    ? null
    : enterListKey(e, {
        nothingFocused: nothingFocused(
          document.activeElement,
          document.body,
          document.querySelector('main'),
        ),
        overlayOpen: overlayOpenIn(document),
        phone: viewport.isPhone,
      });
