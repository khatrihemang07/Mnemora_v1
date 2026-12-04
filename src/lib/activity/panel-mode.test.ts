import { describe, expect, it } from 'vitest';
import { MIN_LIST_PX, PANEL_PX, panelAsSheet } from './panel-mode';

describe('panelAsSheet', () => {
  it('is a Sheet on a phone whatever the width', () => {
    expect(panelAsSheet(2000, true)).toBe(true);
  });

  it('is a Sheet when list plus panel do not fit', () => {
    expect(panelAsSheet(MIN_LIST_PX + PANEL_PX - 1, false)).toBe(true);
    expect(panelAsSheet(500, false)).toBe(true);
  });

  it('is a side panel when the list keeps its minimum width', () => {
    expect(panelAsSheet(MIN_LIST_PX + PANEL_PX, false)).toBe(false);
    expect(panelAsSheet(1000, false)).toBe(false);
  });

  it('is a side panel before the width is measured', () => {
    expect(panelAsSheet(0, false)).toBe(false);
  });
});
