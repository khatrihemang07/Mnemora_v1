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
});
