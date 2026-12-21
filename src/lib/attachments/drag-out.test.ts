import { describe, expect, it } from 'vitest';
import { createDragGesture, DRAG_THRESHOLD } from './drag-out';

const view = () => ({ width: 800, height: 600 });
const mouse = (clientX: number, clientY: number) => ({
  clientX,
  clientY,
  pointerType: 'mouse',
  button: 0,
});

describe('the drag-out gesture', () => {
  it('does not start for a click or a small wobble', () => {
    const g = createDragGesture(view);
    g.down(mouse(100, 100));
    expect(g.move(mouse(104, 103))).toBe(false);
    expect(g.move(mouse(100 + DRAG_THRESHOLD - 2, 100))).toBe(false);
  });

  it('starts once the mouse is past the threshold, and only once per press', () => {
    const g = createDragGesture(view);
    g.down(mouse(100, 100));
    expect(g.move(mouse(100 + DRAG_THRESHOLD, 100))).toBe(true);
    expect(g.move(mouse(300, 300))).toBe(false);
    g.down(mouse(100, 100));
    expect(g.move(mouse(100, 100 + DRAG_THRESHOLD))).toBe(true);
  });

  it('starts when the pointer leaves the window, however little it moved', () => {
    const g = createDragGesture(view);
    g.down(mouse(799, 300));
    expect(g.move(mouse(803, 300))).toBe(true);
  });

  it('never starts without a press, after it ends, for touch, or for another button', () => {
    const g = createDragGesture(view);
    expect(g.move(mouse(500, 500))).toBe(false);
    g.down(mouse(10, 10));
    g.end();
    expect(g.move(mouse(500, 500))).toBe(false);
    g.down({ clientX: 10, clientY: 10, pointerType: 'touch' });
    expect(g.move(mouse(500, 500))).toBe(false);
    g.down({ clientX: 10, clientY: 10, pointerType: 'mouse', button: 2 });
    expect(g.move(mouse(500, 500))).toBe(false);
  });
});
