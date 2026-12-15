import { describe, expect, it } from 'vitest';
import type { Parsed } from '../../lib/ipc/bindings';
import { foldName } from '../../lib/ipc/mock-todo';
import { parseText } from '../../lib/ipc/mock-todo-parse';
import {
  type CaptureWords,
  caretUntouchedSinceTap,
  ignoreWord,
  NO_WORDS,
  pruneWords,
  spanAt,
  unchangedRanges,
} from './capture';

// The box's reading loop, without a screen: the same parser the browser mock runs (and Rust, see
// the shared fixtures), the same decisions about words (`ignoreWord`, `pruneWords`, `spanAt`).
// Today is Tuesday 15 Dec 2026.

const read = (text: string, words: CaptureWords = NO_WORDS, frozen: [number, number][] = []) =>
  parseText(
    {
      text,
      ignored: words.ignored,
      frozen: frozen.map(([start, end]) => ({ start, end })),
      today: '2026-12-15',
      now: '10:00',
      week_start: 'mon',
    },
    [],
    foldName,
  );

/** What the box shows: the winner of each kind, as the highlight, once the reading settles. */
function settle(text: string, words: CaptureWords): { parsed: Parsed; words: CaptureWords } {
  const parsed = read(text, words);
  return {
    parsed,
    words: pruneWords(words, [...parsed.spans, ...parsed.alternatives, ...parsed.ignored]),
  };
}

describe('tap to dismiss', () => {
  it('walks back through the earlier phrases of the kind, then reads nothing', () => {
    const text = 'Ndksne tom tod next weekend this Sunday next sun current weekend';
    let words = NO_WORDS;
    const seen: string[] = [];
    for (let i = 0; i < 8; i++) {
      const { parsed } = settle(text, words);
      const date = parsed.spans.find((s) => s.kind === 'date');
      if (!date) {
        seen.push(`none:${parsed.date}`);
        break;
      }
      seen.push(`${date.word}:${parsed.date}`);
      // A tap inside the highlight finds that very span.
      const mid = Math.floor((date.start + date.end) / 2);
      expect(spanAt(parsed.spans, mid)).toBe(date);
      words = ignoreWord(words, date.key);
    }
    expect(seen).toEqual([
      'weekend:2026-12-19',
      'next sun:2026-12-27',
      'this Sunday:2026-12-20',
      'next weekend:2026-12-26',
      'tod:2026-12-15',
      'tom:2026-12-16',
      'none:null',
    ]);
  });

  it('a dismissed phrase stays plain and in the title; the same word typed later is read', () => {
    let words = NO_WORDS;
    words = ignoreWord(words, 'date:tod:1');
    const first = settle('x tod', words);
    expect(first.parsed.spans).toEqual([]);
    expect(first.parsed.title).toBe('x tod');
    const again = settle('x tod tod', first.words);
    expect(again.parsed.spans.map((s) => [s.word, s.start])).toEqual([['tod', 6]]);
    expect(again.parsed.title).toBe('x tod');
  });
});

describe('⌫ just deletes, and the shorter text is read again', () => {
  it('mon, mond, monda, monday', () => {
    const dates = ['x monday', 'x monda', 'x mond', 'x mon'].map((t) => read(t).date);
    expect(dates).toEqual(['2026-12-21', null, null, '2026-12-21']);
  });

  it('an earlier winner shows while the longer word does not match yet', () => {
    expect(read('x tom mond').spans.map((s) => s.word)).toEqual(['tom']);
  });
});

describe('what is added', () => {
  it('sends the text without the winning phrases, and keeps the rest as typed', () => {
    const p = read('Jdjs tod tom sun mon next month');
    expect(p.title).toBe('Jdjs tod tom sun mon');
    expect(p.date).toBe('2027-01-15');
  });

  it('keeps the whole text when the words are all there is', () => {
    expect(read('tomorrow').title).toBe('tomorrow');
  });
});

describe('Quick edit does not read the old title again', () => {
  it('only the new words are read and cut', () => {
    const old = 'Pay rent tomorrow';
    const typed = 'Pay rent tomorrow fri';
    const frozen = unchangedRanges(old, typed).map((r): [number, number] => [r.start, r.end]);
    const p = read(typed, NO_WORDS, frozen);
    expect(p.spans.map((s) => s.word)).toEqual(['fri']);
    expect(p.title).toBe('Pay rent tomorrow');
  });
});

describe('caretUntouchedSinceTap', () => {
  const tapped = { text: 'call mum friday', start: 12, end: 12 };
  it('allows the restore while nothing changed since the tap', () => {
    expect(caretUntouchedSinceTap(tapped, { ...tapped })).toBe(true);
  });
  it('refuses once a key changed the text', () => {
    expect(caretUntouchedSinceTap(tapped, { text: 'call mum fridayx', start: 13, end: 13 })).toBe(
      false,
    );
  });
  it('refuses when the caret moved without a text change', () => {
    expect(caretUntouchedSinceTap(tapped, { ...tapped, start: 3, end: 3 })).toBe(false);
  });
});
