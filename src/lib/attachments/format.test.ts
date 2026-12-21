import { describe, expect, it } from 'vitest';
import { ATTACHMENT_MAX_BYTES } from '../ipc/bindings';
import { fileKind, formatSize, isImage } from './format';

describe('formatSize', () => {
  it('reads in decimal units', () => {
    expect(formatSize(0)).toBe('0 B');
    expect(formatSize(999)).toBe('999 B');
    expect(formatSize(1500)).toBe('1.5 KB');
    expect(formatSize(284_000)).toBe('284 KB');
    expect(formatSize(2_000_000)).toBe('2 MB');
    expect(formatSize(ATTACHMENT_MAX_BYTES)).toBe('26.2 MB'); // the 25 MiB limit, as a file manager counts
  });
});

describe('fileKind', () => {
  it('sorts by type, then by extension', () => {
    expect(isImage('image/png')).toBe(true);
    expect(fileKind('image/jpeg')).toBe('image');
    expect(fileKind('application/pdf')).toBe('pdf');
    expect(fileKind('application/octet-stream', 'a.PDF')).toBe('pdf');
    expect(fileKind('text/plain')).toBe('text');
    expect(fileKind('application/zip')).toBe('archive');
    expect(fileKind('application/octet-stream', 'x.bin')).toBe('file');
  });
});
