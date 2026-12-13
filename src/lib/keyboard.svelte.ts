import { isKeyboardOpen, keyboardInset } from './keyboard-inset';
import { isMobileOs } from './platform';

/**
 * The on-screen keyboard, from `visualViewport`: the one source of its height. The app shell pads
 * its bottom by `inset` so everything above the keyboard stays visible. Always closed off mobile.
 * `open` goes by how much the visual viewport shrank, not by `inset`: when the WebView pans the visual
 * viewport to reveal the caret, `inset` falls (to near 0 once fully panned) while the keyboard is
 * still up, and a fixed bottom sheet must keep riding on the remaining `inset`.
 */
class Keyboard {
  inset = $state(0);
  /** How tall the keyboard is, however the WebView is panned. */
  height = $state(0);
  open = $derived(isKeyboardOpen(this.height));

  constructor() {
    const vv = typeof window === 'undefined' ? null : window.visualViewport;
    if (!vv || !isMobileOs) return;
    const update = () => {
      this.height = Math.max(0, Math.round(window.innerHeight - vv.height));
      this.inset = keyboardInset(window.innerHeight, vv.height, vv.offsetTop);
    };
    update();
    vv.addEventListener('resize', update);
    vv.addEventListener('scroll', update);
  }
}

export const keyboard = new Keyboard();
