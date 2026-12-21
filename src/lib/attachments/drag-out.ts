/**
 * When a press on a file becomes a native drag out to Finder. A click still opens the file and a
 * right-click still opens the menu, so the drag starts only once the mouse has moved well away from
 * where it went down (`DRAG_THRESHOLD`) or has left the window (`EDGE`), whichever comes first.
 * Touch never starts it: a finger has its own long-press menu.
 */
export const DRAG_THRESHOLD = 24;
/** How far past the window edge (px) the pointer must be to count as having left it. */
export const EDGE = 2;

/** The part of a pointer event the gesture reads. */
export interface PointerPoint {
  clientX: number;
  clientY: number;
  pointerType?: string;
  button?: number;
}

export interface DragGesture {
  /** A press. Only the primary button of a mouse arms the gesture. */
  down(e: PointerPoint): void;
  /** A move. True exactly once per press: the moment a native drag should start. */
  move(e: PointerPoint): boolean;
  /** The press ended or was cancelled. */
  end(): void;
}

export function createDragGesture(
  viewport: () => { width: number; height: number } = () => ({
    width: window.innerWidth,
    height: window.innerHeight,
  }),
): DragGesture {
  let from: { x: number; y: number } | null = null;
  return {
    down(e) {
      const mouse = (e.pointerType ?? 'mouse') === 'mouse';
      from = mouse && (e.button ?? 0) === 0 ? { x: e.clientX, y: e.clientY } : null;
    },
    move(e) {
      if (!from) return false;
      const { width, height } = viewport();
      const outside =
        e.clientX < -EDGE ||
        e.clientY < -EDGE ||
        e.clientX > width + EDGE ||
        e.clientY > height + EDGE;
      const far = Math.hypot(e.clientX - from.x, e.clientY - from.y) >= DRAG_THRESHOLD;
      if (!outside && !far) return false;
      from = null;
      return true;
    },
    end() {
      from = null;
    },
  };
}

/** Shown under the pointer for a file with no thumbnail: a small page. */
export const FILE_ICON =
  'data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAADAAAAAwCAYAAABXAvmHAAAAfElEQVR42u3ZOwqAMABEQY9t6fFSehALb6BYCCL+mqgL8yD9TpVAmkaSImrbbnrzRANK6esBhmGsepbxsYB1fCRgOz4OsB8fBTgaHwM4Gx8BuBr/e8Dd+F8DnoyPvsiqPyUAAAAAAAAAAAAAAAAAAAAAvgH4ofkKIElVmgEHv6EEmWlTZAAAAABJRU5ErkJggg==';
