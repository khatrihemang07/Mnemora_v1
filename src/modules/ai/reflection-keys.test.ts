import { describe, expect, it } from 'vitest';
import { reflectionKey } from './reflection-keys';

const press = (key: string, extra: Partial<KeyboardEvent> = {}) =>
  ({
    key,
    metaKey: false,
    ctrlKey: false,
    altKey: false,
    shiftKey: false,
    ...extra,
  }) as KeyboardEvent;
const free = { target: null, overlayOpen: false };

describe('the keys of the Reflections page', () => {
  it('steps with the arrows', () => {
    expect(reflectionKey(press('ArrowLeft'), free)).toBe('back');
    expect(reflectionKey(press('ArrowRight'), free)).toBe('forward');
  });

  it('switches kind with D, W and M, either case', () => {
    expect(reflectionKey(press('d'), free)).toBe('day');
    expect(reflectionKey(press('W'), free)).toBe('week');
    expect(reflectionKey(press('m'), free)).toBe('month');
  });

  it('jumps to the current period with . and opens the picker with /', () => {
    expect(reflectionKey(press('.'), free)).toBe('today');
    expect(reflectionKey(press('/'), free)).toBe('picker');
  });

  it('leaves T, G and every other key alone', () => {
    expect(reflectionKey(press('t'), free)).toBeNull();
    expect(reflectionKey(press('g'), free)).toBeNull();
    expect(reflectionKey(press('ArrowUp'), free)).toBeNull();
  });

  it('does nothing while typing, with a menu or sheet open, or with a modifier', () => {
    const field = { closest: (selector: string) => (selector.includes('input') ? {} : null) };
    expect(reflectionKey(press('ArrowLeft'), { target: field, overlayOpen: false })).toBeNull();
    expect(reflectionKey(press('ArrowLeft'), { target: null, overlayOpen: true })).toBeNull();
    expect(reflectionKey(press('d', { metaKey: true }), free)).toBeNull();
    expect(reflectionKey(press('ArrowLeft', { altKey: true }), free)).toBeNull();
  });
});
