import { describe, expect, it } from 'vitest';
import { CARET_ROOM_LINES, caretMargins } from './scroll-margins';

describe('caretMargins', () => {
  it('keeps about three lines of room on both sides plus what covers the edge', () => {
    expect(CARET_ROOM_LINES).toBe(3);
    expect(caretMargins({ bottom: 24 }, 20)).toEqual({ top: 60, bottom: 84 });
    expect(caretMargins({ top: 10 }, 20)).toEqual({ top: 70, bottom: 60 });
  });

  it('with no cover it is the room alone', () => {
    expect(caretMargins({}, 18)).toEqual({ top: 54, bottom: 54 });
  });

  it('never takes more than half of a short scroller, keeping the top and bottom in proportion', () => {
    // 192px box: 60 + 84 would leave 48px for the caret.
    expect(caretMargins({ bottom: 24 }, 20, 192)).toEqual({ top: 40, bottom: 56 });
    const m = caretMargins({}, 26, 192);
    expect(m.top + m.bottom).toBeLessThanOrEqual(96);
    expect(m.top).toBe(m.bottom);
  });

  it('leaves margins that already fit alone', () => {
    expect(caretMargins({}, 18, 600)).toEqual({ top: 54, bottom: 54 });
  });

  it('with no room measured yet (0 tall) takes nothing', () => {
    expect(caretMargins({}, 18, 0)).toEqual({ top: 0, bottom: 0 });
  });
});
