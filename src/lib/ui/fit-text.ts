/**
 * The width that ends a cut name right after its ellipsis. CSS cuts at a whole letter but keeps the
 * box as wide as the room it had, which leaves a gap before what follows (a closing quote).
 * `widthTo(n)` is the width of the first `n` of `length` characters. Null when the whole text fits.
 */
export function fittedWidth(
  widthTo: (n: number) => number,
  length: number,
  room: number,
  ellipsis: number,
): number | null {
  if (widthTo(length) <= room) return null;
  let low = 0;
  let high = length - 1;
  while (low < high) {
    const mid = Math.ceil((low + high) / 2);
    if (widthTo(mid) + ellipsis <= room) low = mid;
    else high = mid - 1;
  }
  return Math.ceil(widthTo(low) + ellipsis);
}

/**
 * Narrows a `truncate` element holding one text to its fitted width. Call once it is laid out; the
 * whole text stays in the DOM, and CSS still draws the ellipsis.
 */
export function fitCut(el: HTMLElement): void {
  el.style.width = '';
  const text = el.firstChild;
  if (!(text instanceof Text) || el.scrollWidth <= el.clientWidth) return;
  const range = document.createRange();
  range.setStart(text, 0);
  const widthTo = (n: number) => {
    range.setEnd(text, n);
    return range.getBoundingClientRect().width;
  };
  const context = document.createElement('canvas').getContext('2d');
  if (!context) return;
  context.font = getComputedStyle(el).font;
  const width = fittedWidth(
    widthTo,
    text.length,
    el.getBoundingClientRect().width,
    context.measureText('…').width,
  );
  if (width !== null) el.style.width = `${width}px`;
}

/**
 * How many letters of a name to keep so that `fits` holds; null when all of them do. `fits(n)` lays
 * the name out as its first `n` letters and says whether everything is still on screen.
 */
export function keptLetters(length: number, fits: (n: number) => boolean): number | null {
  if (fits(length)) return null;
  let low = 0;
  let high = length - 1;
  while (low < high) {
    const mid = Math.ceil((low + high) / 2);
    if (fits(mid)) low = mid;
    else high = mid - 1;
  }
  return low;
}

/**
 * The phone's toast wraps to two lines: where they are too few, the name gives way so that the words
 * after it ("and 3 sub-tasks") stay. `box` is the two-line box, `name` holds `words` as one text.
 */
export function fitLines(box: Element, name: HTMLElement, words: string): void {
  const text = name.firstChild;
  if (!(text instanceof Text)) return;
  const letters = [...words];
  const show = (n: number) => {
    text.data = n === letters.length ? words : `${letters.slice(0, n).join('').trimEnd()}…`;
  };
  const kept = keptLetters(letters.length, (n) => {
    show(n);
    return box.scrollHeight <= box.clientHeight;
  });
  show(kept ?? letters.length);
}
