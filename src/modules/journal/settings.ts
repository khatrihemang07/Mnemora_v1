import type { JsonValue } from '../../lib/ipc/bindings';

export type JournalFont = 'serif' | 'sans';
export type JournalWidth = 'narrow' | 'default' | 'wide';

/** Typed view of the `journal.*` Preferences. Rust validates; this only narrows and fills fallbacks. */
export interface JournalSettings {
  font: JournalFont;
  width: JournalWidth;
  /** The "N entries · N words" line in Page headers. */
  pageSummary: boolean;
}

/**
 * Column width per setting, in rem so it scales with Text size: about 60, 72 and 90 characters of
 * the body font. The column shrinks below this to fill a narrow window. `RAIL_OUTSIDE` below is derived from it.
 */
export const WIDTH_REM: Record<JournalWidth, number> = { narrow: 35.5, default: 42.5, wide: 53 };

/** The CSS length of the text column for a width setting. */
export const columnWidth = (width: JournalWidth): string => `${WIDTH_REM[width]}rem`;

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
export const RAIL_OUTSIDE: Record<JournalWidth, string> = {
  narrow:
    '@min-[57.5rem]:right-auto @min-[57.5rem]:left-full @min-[57.5rem]:ml-3 @min-[57.5rem]:items-start',
  default:
    '@min-[64.5rem]:right-auto @min-[64.5rem]:left-full @min-[64.5rem]:ml-3 @min-[64.5rem]:items-start',
  wide: '@min-[75rem]:right-auto @min-[75rem]:left-full @min-[75rem]:ml-3 @min-[75rem]:items-start',
};

const FONTS: readonly JournalFont[] = ['serif', 'sans'];
const WIDTHS: readonly JournalWidth[] = ['narrow', 'default', 'wide'];

export function readJournal(values: Record<string, JsonValue> = {}): JournalSettings {
  const font = values['journal.font'];
  const width = values['journal.width'];
  return {
    font: FONTS.includes(font as JournalFont) ? (font as JournalFont) : 'serif',
    width: WIDTHS.includes(width as JournalWidth) ? (width as JournalWidth) : 'default',
    pageSummary: values['journal.page_summary'] !== false,
  };
}
