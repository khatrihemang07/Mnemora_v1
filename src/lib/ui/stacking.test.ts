import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';

/**
 * Stacking rule: Sheets, Dialog layers, Popovers and Menus all sit at z-50 and the later one opened
 * is the one on top (each portals to the end of `<body>`). A layer that opens things of its own
 * (the Quick add card opens the Date sheet, the List picker, Priority) must stay at that same z-50,
 * never above it, or what it opens would open behind it.
 */
const source = (path: string) => readFileSync(new URL(path, import.meta.url), 'utf8');
const zOf = (text: string) => [...text.matchAll(/(?<![\w-])z-(\d+)\b/g)].map((m) => Number(m[1]));

describe('layers that open other layers', () => {
  it.each([
    ['ModalLayer', './ModalLayer.svelte'],
    ['the Quick add card', '../../modules/todo/QuickAddCard.svelte'],
  ])('%s is no higher than a Sheet (z-50)', (_name, path) => {
    const zs = zOf(source(path));
    expect(zs.length).toBeGreaterThan(0);
    expect(Math.max(...zs)).toBeLessThanOrEqual(50);
  });

  it('the Sheet and Popover that open over them are at z-50 too', () => {
    expect(zOf(source('./Sheet.svelte'))).toContain(50);
    expect(zOf(source('./Popover.svelte'))).toContain(50);
  });
});
