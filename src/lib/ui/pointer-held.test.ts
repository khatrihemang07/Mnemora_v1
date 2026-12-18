import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

type Module = typeof import('./pointer-held');

/** A window that is only an event target, as the tests run without a DOM. */
function fire(win: EventTarget, type: string, pointerType?: string, target?: unknown) {
  const event = new Event(type);
  if (pointerType) Object.assign(event, { pointerType });
  // A capture listener on the window also sees events aimed at elements inside it.
  if (target) Object.defineProperty(event, 'target', { value: target });
  win.dispatchEvent(event);
}

describe('pointer-held', () => {
  let win: EventTarget;
  let held: Module;

  beforeEach(async () => {
    vi.useFakeTimers();
    win = new EventTarget();
    vi.stubGlobal('window', win);
    vi.resetModules();
    held = await import('./pointer-held');
  });

  afterEach(() => {
    vi.useRealTimers();
    vi.unstubAllGlobals();
  });

  it('holds while a finger is down and lets go when it is lifted', () => {
    fire(win, 'pointerdown', 'touch');
    expect(held.pointerHeld()).toBe(true);
    fire(win, 'pointerup', 'touch');
    expect(held.pointerHeld()).toBe(false);
  });

  it('counts a pen but never a mouse', () => {
    fire(win, 'pointerdown', 'mouse');
    expect(held.pointerHeld()).toBe(false);
    fire(win, 'pointerdown', 'pen');
    expect(held.pointerHeld()).toBe(true);
  });

  it('forgets a press that never got its release when the window loses focus', () => {
    fire(win, 'pointerdown', 'touch');
    fire(win, 'blur');
    expect(held.pointerHeld()).toBe(false);
  });

  it('ignores the blur of an element, which the capture phase also sees', () => {
    fire(win, 'pointerdown', 'touch');
    fire(win, 'blur', undefined, {});
    expect(held.pointerHeld()).toBe(true);
  });

  it('keeps a pending afterRelease waiting through an element blur', () => {
    const fn = vi.fn();
    fire(win, 'pointerdown', 'touch');
    held.afterRelease(fn, 120);
    fire(win, 'blur', undefined, {});
    vi.advanceTimersByTime(500);
    expect(fn).not.toHaveBeenCalled();
    fire(win, 'pointerup', 'touch');
    vi.advanceTimersByTime(120);
    expect(fn).toHaveBeenCalledOnce();
  });

  it('keeps a held finger when a context menu opens, as an Android long-press does', () => {
    fire(win, 'pointerdown', 'touch');
    fire(win, 'contextmenu');
    expect(held.pointerHeld()).toBe(true);
  });

  it('never counts a mouse right-click, which has no release on a Mac', () => {
    fire(win, 'pointerdown', 'mouse');
    fire(win, 'contextmenu');
    expect(held.pointerHeld()).toBe(false);
  });

  it('runs at once when nothing is held', () => {
    const fn = vi.fn();
    held.afterRelease(fn);
    expect(fn).toHaveBeenCalledOnce();
  });

  it('waits for the release and a beat before running', () => {
    const fn = vi.fn();
    fire(win, 'pointerdown', 'touch');
    held.afterRelease(fn, 120);
    expect(fn).not.toHaveBeenCalled();
    fire(win, 'pointerup', 'touch');
    expect(fn).not.toHaveBeenCalled();
    vi.advanceTimersByTime(120);
    expect(fn).toHaveBeenCalledOnce();
  });

  it('still runs when the press is lost to a blur instead of a release', () => {
    const fn = vi.fn();
    fire(win, 'pointerdown', 'touch');
    held.afterRelease(fn, 120);
    fire(win, 'blur');
    vi.advanceTimersByTime(120);
    expect(fn).toHaveBeenCalledOnce();
  });

  it('does not run when cancelled', () => {
    const fn = vi.fn();
    fire(win, 'pointerdown', 'touch');
    const cancel = held.afterRelease(fn, 120);
    expect(fn).not.toHaveBeenCalled();
    cancel();
    fire(win, 'pointerup', 'touch');
    vi.advanceTimersByTime(500);
    expect(fn).not.toHaveBeenCalled();
  });
});
