import { describe, expect, it } from 'vitest';
import { RAIL_GUTTER_REM, RAIL_OUTSIDE, WIDTH_REM } from './page-width';

describe('page width', () => {
  it('maps the three options to growing rem widths, Default staying 42.5rem', () => {
    expect(WIDTH_REM).toEqual({ narrow: 35.5, default: 42.5, wide: 53 });
  });
});

describe('RAIL_OUTSIDE', () => {
  it('switches on at the column width plus the gutter, for every width', () => {
    for (const w of ['narrow', 'default', 'wide'] as const) {
      const rems = [...RAIL_OUTSIDE[w].matchAll(/@min-\[([\d.]+)rem\]:/g)].map((m) => Number(m[1]));
      expect(rems.length).toBeGreaterThan(0);
      for (const rem of rems) expect(rem).toBe(WIDTH_REM[w] + RAIL_GUTTER_REM);
    }
  });
});
