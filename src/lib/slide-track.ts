import { cssTimeMs } from './css-time';
import { prefersReducedMotion } from './ui/reduced-motion';

/**
 * The shape the touch surface (`swipeSurface`) and the trackpad pager (`strokePager`) share: an
 * element that follows the fingers by a transform painted once a frame, inside a parent that is
 * clipped while it moves, then slides to where the release is heading on the compositor and goes
 * back to having no transform at all. The two differ only in what drives them.
 */

/** A settle takes this many `--dur` (zero under Reduce motion); a page leaving takes one. */
export const SETTLE_DURS = 2;

export type Axis = 'x' | 'y';

const token = (name: string) =>
  getComputedStyle(document.documentElement).getPropertyValue(name).trim();

/** `translate3d` of `px` along `axis`. */
export const translate = (axis: Axis, px: number): string =>
  axis === 'x' ? `translate3d(${px}px,0,0)` : `translate3d(0,${px}px,0)`;

/** How long a slide of `durs` `--dur` (of which `fraction` is left) takes: nothing under Reduce motion. */
export function slideMs(durs: number, fraction = 1): number {
  return prefersReducedMotion() ? 0 : cssTimeMs(token('--dur')) * durs * fraction;
}

/** Resolves on the next frame. */
export const nextFrame = (): Promise<void> =>
  new Promise<void>((done) => requestAnimationFrame(() => done()));

export interface SlideTrack {
  /** Where the element stands, in px along the axis. */
  readonly offset: number;
  /** The element has been activated and not yet cleared. */
  readonly active: boolean;
  /** The track was destroyed: whatever was in flight must not call out any more. */
  readonly gone: boolean;
  /** Sets the offset and paints it on the next frame (`frame` runs after the paint). */
  paint(px: number, frame?: () => void): void;
  /** The drag is ours: the element may now move, its parent clipped. True the first time only. */
  activate(): boolean;
  /** Back to idle: no transform, nothing clipped, nothing pending. */
  clear(): void;
  /** Slides the element from `from` to `to` over `ms`, then leaves it there. */
  slide(el: HTMLElement, from: number, to: number, ms: number): Promise<void>;
  /** Jumps a running slide to its end (a touch that catches the page mid-settle). */
  finish(): void;
  /** Ends the track for good: cancels the frame and the slide, and silences them. */
  destroy(): void;
}

/** The track of `element` along `axis`; `element` is read each time, as the page behind it may remount. */
export function createSlideTrack(
  axis: Axis,
  element: () => HTMLElement | null | undefined,
): SlideTrack {
  let offset = 0;
  let raf = 0;
  let anim: Animation | null = null;
  let gone = false;
  let active = false;
  let clipped: { el: HTMLElement; value: string } | null = null;
  const prop = axis === 'x' ? 'overflowX' : 'overflowY';

  const stopFrame = () => {
    cancelAnimationFrame(raf);
    raf = 0;
  };

  return {
    get offset() {
      return offset;
    },
    get active() {
      return active;
    },
    get gone() {
      return gone;
    },
    paint(px, frame) {
      offset = px;
      if (raf || gone) return;
      raf = requestAnimationFrame(() => {
        raf = 0;
        const el = element();
        if (el) el.style.transform = translate(axis, offset);
        frame?.();
      });
    },
    activate() {
      const el = element();
      if (!el || active) return false;
      active = true;
      const parent = el.parentElement;
      if (parent && !clipped) {
        clipped = { el: parent, value: parent.style[prop] };
        parent.style[prop] = 'clip';
      }
      el.style.willChange = 'transform';
      return true;
    },
    clear() {
      stopFrame();
      const el = element();
      if (el) {
        el.style.transform = '';
        el.style.willChange = '';
      }
      if (clipped) {
        clipped.el.style[prop] = clipped.value;
        clipped = null;
      }
      offset = 0;
      active = false;
    },
    async slide(el, from, to, ms) {
      stopFrame();
      if (ms > 0 && from !== to) {
        const a = el.animate(
          [{ transform: translate(axis, from) }, { transform: translate(axis, to) }],
          {
            duration: ms,
            easing: token('--ease') || 'ease-out',
            fill: 'forwards',
          },
        );
        anim = a;
        try {
          await a.finished;
        } catch {
          // cancelled: fall through to the end state
        }
        if (gone) return;
        // The end state goes in before the animation leaves, so no frame shows the page elsewhere.
        el.style.transform = translate(axis, to);
        a.cancel();
        if (anim === a) anim = null;
      } else {
        el.style.transform = translate(axis, to);
      }
      offset = to;
    },
    finish() {
      anim?.finish();
    },
    destroy() {
      gone = true;
      stopFrame();
      anim?.cancel();
      anim = null;
    },
  };
}
