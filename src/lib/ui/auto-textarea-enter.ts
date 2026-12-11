/**
 * Whether Enter in an AutoTextarea adds a line break instead of being swallowed. Shift+Enter does in
 * a `multiline` field; `enterBreaks` makes plain Enter do it too (the AI composer on a phone, where
 * the round button sends).
 */
export function enterBreaksLine(opts: {
  shiftKey: boolean;
  multiline: boolean;
  enterBreaks: boolean;
}): boolean {
  return opts.enterBreaks || (opts.multiline && opts.shiftKey);
}

/**
 * The height an AutoTextarea takes for its text: the whole text, or with a `maxHeight` cap no more
 * than that, in which case the field scrolls inside instead of growing.
 */
export function fitHeight(
  contentHeight: number,
  maxHeight: number | null,
): { height: number; scrolls: boolean } {
  if (maxHeight === null || contentHeight <= maxHeight)
    return { height: contentHeight, scrolls: false };
  return { height: maxHeight, scrolls: true };
}
