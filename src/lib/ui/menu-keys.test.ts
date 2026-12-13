import { describe, expect, it } from 'vitest';
import { itemForKey } from './menu-keys';

const items = [{ shortcut: '1' }, { shortcut: '2' }, { shortcut: '3', disabled: true }, {}];

describe('itemForKey', () => {
  it('finds the item whose shortcut was pressed', () => {
    expect(itemForKey(items, { key: '2' })).toBe(items[1]);
  });

  it('ignores other keys, disabled items, modifiers and a held key', () => {
    expect(itemForKey(items, { key: '5' })).toBeNull();
    expect(itemForKey(items, { key: '3' })).toBeNull();
    expect(itemForKey(items, { key: '1', metaKey: true })).toBeNull();
    expect(itemForKey(items, { key: '1', ctrlKey: true })).toBeNull();
    expect(itemForKey(items, { key: '1', altKey: true })).toBeNull();
    expect(itemForKey(items, { key: '1', repeat: true })).toBeNull();
  });
});
