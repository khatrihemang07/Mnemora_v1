import { afterEach, describe, expect, it } from 'vitest';
import { filesForPastedText, forgetCopy, insertedText, normalise, rememberCopy } from './last-copy';
import type { CopiedFile } from './payload';

const file = (name: string): CopiedFile => ({
  sha256: 'ab'.repeat(32),
  name,
  mime: 'image/png',
  size: 1,
  width: null,
  height: null,
  thumb: true,
});

afterEach(forgetCopy);

describe('last copy', () => {
  it('brings the files when the pasted text is the copied text', () => {
    rememberCopy('Meter reading\nphoto attached', [file('a.png')]);
    expect(filesForPastedText('Meter reading\nphoto attached')).toHaveLength(1);
  });

  it('ignores whitespace differences', () => {
    rememberCopy('one  two\n\nthree ', [file('a.png')]);
    expect(filesForPastedText('  one two three')).toHaveLength(1);
    expect(normalise(' a \n b ')).toBe('a b');
  });

  it('brings nothing for other text, empty text or no copy', () => {
    expect(filesForPastedText('anything')).toEqual([]);
    rememberCopy('hello', [file('a.png')]);
    expect(filesForPastedText('hello there')).toEqual([]);
    expect(filesForPastedText('')).toEqual([]);
    expect(filesForPastedText(null)).toEqual([]);
  });

  it('forgets the files when a later copy has none, or has no text', () => {
    rememberCopy('hello', [file('a.png')]);
    rememberCopy('hello', []);
    expect(filesForPastedText('hello')).toEqual([]);
    rememberCopy('  ', [file('a.png')]);
    expect(filesForPastedText('  ')).toEqual([]);
  });
});

describe('insertedText', () => {
  it('finds what was pasted in the middle, at the start and at the end', () => {
    expect(insertedText('ab', 'aXYb')).toBe('XY');
    expect(insertedText('', 'new')).toBe('new');
    expect(insertedText('old', 'old more')).toBe(' more');
  });

  it('is empty when nothing was added', () => {
    expect(insertedText('same', 'same')).toBe('');
    expect(insertedText('longer', 'short')).toBe('');
  });
});
