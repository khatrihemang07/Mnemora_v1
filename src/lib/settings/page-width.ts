import type { PageWidth } from './core';

/**
 * Column width per Page width setting, in rem so it scales with Text size: about 60, 72 and 90
 * characters of the body font. The column shrinks below this to fill a narrow window. The
 * `--page-width` token in tokens.css holds the same numbers; `RAIL_OUTSIDE` below is derived from them.
 */
export const WIDTH_REM: Record<PageWidth, number> = { narrow: 35.5, default: 42.5, wide: 53 };

/**
 * Extra container width, beyond the column, at which a pill fits in the gutter beside it: about
 * 11rem each side (a "Back to results ×" pill is ~10rem plus a gap). Measured by the container
 * query on the padded content box, so the pills switch about one `--pad` (2rem) later.
 */
export const RAIL_GUTTER_REM = 22;

/**
 * Classes that move the pill rail into the gutter once the feed area is `WIDTH_REM[w] +
 * RAIL_GUTTER_REM` wide. Tailwind needs literal class names, so the numbers are written out; a
 * test keeps them in step with `WIDTH_REM`.
 */
export const RAIL_OUTSIDE: Record<PageWidth, string> = {
  narrow:
    '@min-[57.5rem]:right-auto @min-[57.5rem]:left-full @min-[57.5rem]:ml-3 @min-[57.5rem]:items-start',
  default:
    '@min-[64.5rem]:right-auto @min-[64.5rem]:left-full @min-[64.5rem]:ml-3 @min-[64.5rem]:items-start',
  wide: '@min-[75rem]:right-auto @min-[75rem]:left-full @min-[75rem]:ml-3 @min-[75rem]:items-start',
};

/**
 * The pill rail: one column of floating pills at the column's right edge, inside the column by
 * default and in the gutter beside it on a wide window (`RAIL_OUTSIDE`). `w-max` keeps a pill from
 * being squeezed. Used by the Journal and Activity.
 */
export const RAIL_BASE = 'absolute inset-y-0 right-0 flex w-max flex-col items-end';
