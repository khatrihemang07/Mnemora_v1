import { describe, expect, it } from 'vitest';
import { EDITABLE_SELECTOR, installContextMenuGuard, keepsNativeMenu } from './context-menu';

/** A target that is, or is not, inside something editable. */
const target = (editable: boolean) =>
  ({
    closest: (sel: string) => (editable && sel === EDITABLE_SELECTOR ? {} : null),
  }) as unknown as EventTarget;

describe('keepsNativeMenu', () => {
  it('keeps the menu over something editable', () => {
    expect(keepsNativeMenu(target(true), '')).toBe(true);
  });

  it('hides the menu over anything else, or nothing', () => {
    expect(keepsNativeMenu(target(false), '')).toBe(false);
    expect(keepsNativeMenu(null, '')).toBe(false);
    expect(keepsNativeMenu({} as EventTarget, '')).toBe(false);
  });

  it('keeps the menu over selected text so Copy stays', () => {
    expect(keepsNativeMenu(target(false), 'some words')).toBe(true);
  });

  it('ignores a selection of only spaces', () => {
    expect(keepsNativeMenu(target(false), '  \n')).toBe(false);
  });
});

describe('installContextMenuGuard', () => {
  /** A document that is only an event target with a selection. */
  function setup(selection = '') {
    const doc = new EventTarget() as unknown as Document;
    Object.assign(doc, { defaultView: { getSelection: () => ({ toString: () => selection }) } });
    const remove = installContextMenuGuard(doc);
    const click = (editable: boolean) => {
      const event = new Event('contextmenu', { cancelable: true });
      Object.defineProperty(event, 'target', { value: target(editable) });
      doc.dispatchEvent(event);
      return event;
    };
    return { click, remove };
  }

  it('cancels a right-click on empty space', () => {
    expect(setup().click(false).defaultPrevented).toBe(true);
  });

  it('leaves a right-click in a field or on a selection alone', () => {
    expect(setup().click(true).defaultPrevented).toBe(false);
    expect(setup('picked').click(false).defaultPrevented).toBe(false);
  });

  it('stops once removed', () => {
    const { click, remove } = setup();
    remove();
    expect(click(false).defaultPrevented).toBe(false);
  });
});
