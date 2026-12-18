import { describe, expect, it, vi } from 'vitest';
import { keepsNativeMenu } from './context-menu';

/** An element that answers `closest` as if it sat inside `matching`. */
const inside = (matching: boolean) =>
  ({ closest: () => (matching ? {} : null) }) as unknown as EventTarget;

describe('keepsNativeMenu', () => {
  it('keeps the menu over a field, an editable area or the code editor', () => {
    expect(keepsNativeMenu(inside(true), '')).toBe(true);
  });

  it('hides the menu over anything else', () => {
    expect(keepsNativeMenu(inside(false), '')).toBe(false);
    expect(keepsNativeMenu(null, '')).toBe(false);
    expect(keepsNativeMenu({} as EventTarget, '')).toBe(false);
  });

  it('keeps the menu over selected text so Copy stays', () => {
    expect(keepsNativeMenu(inside(false), 'some words')).toBe(true);
  });

  it('ignores a selection of only spaces', () => {
    expect(keepsNativeMenu(inside(false), '  \n')).toBe(false);
  });

  it('asks for editable targets by selector', () => {
    const closest = vi.fn(() => null);
    keepsNativeMenu({ closest } as unknown as EventTarget, '');
    const asked = String((closest.mock.calls[0] as unknown[])[0]);
    for (const part of ['input', 'textarea', 'contenteditable', '.cm-editor'])
      expect(asked).toContain(part);
  });
});
