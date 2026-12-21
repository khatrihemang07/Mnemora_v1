import { describe, expect, it } from 'vitest';
import {
  dragHasFiles,
  pasteIntent,
  stopsAndroidPaste,
  type TransferLike,
  transferFiles,
} from './paste';
import { ATTACHMENTS_MIME, encodePayload } from './payload';

const png = new File([new Uint8Array(3)], 'image.png', { type: 'image/png' });
const doc = new File([new Uint8Array(5)], 'a.pdf', { type: 'application/pdf' });

function transfer(parts: {
  files?: File[];
  items?: File[];
  data?: Record<string, string>;
}): TransferLike {
  return {
    files: parts.files ?? [],
    items: (parts.items ?? []).map((f) => ({ kind: 'file', getAsFile: () => f })),
    getData: (t) => parts.data?.[t] ?? '',
  };
}

describe('transferFiles', () => {
  it('reads files, and falls back to items for a pasted screenshot', () => {
    expect(transferFiles(transfer({ files: [png, doc] }))).toEqual([png, doc]);
    expect(transferFiles(transfer({ items: [png] }))).toEqual([png]);
  });

  it('never lists a file twice', () => {
    expect(transferFiles(transfer({ files: [png], items: [png] }))).toEqual([png]);
  });

  it('skips text items', () => {
    const dt: TransferLike = {
      items: [{ kind: 'string', getAsFile: () => null }],
      getData: () => '',
    };
    expect(transferFiles(dt)).toEqual([]);
  });
});

describe('pasteIntent', () => {
  it('takes a screenshot over: attached, and nothing inserted', () => {
    const i = pasteIntent(transfer({ files: [png] }));
    expect(i).toMatchObject({ files: [png], takeOver: true });
  });

  it('takes files copied in Finder over even though their name comes along as text', () => {
    const i = pasteIntent(transfer({ files: [doc], data: { 'text/plain': 'a.pdf' } }));
    expect(i.takeOver).toBe(true);
    expect(i.files).toEqual([doc]);
  });

  it('leaves a picture inside copied HTML text to the field: text keeps working', () => {
    const html = '<p>Quarterly numbers</p><img src="x">';
    const i = pasteIntent(transfer({ files: [png], data: { 'text/html': html } }));
    expect(i).toEqual({ files: [], copied: [], takeOver: false });
  });

  it('takes over a picture copied from a web page (HTML is only the img tag)', () => {
    const i = pasteIntent(
      transfer({
        files: [png],
        data: { 'text/html': '<meta charset="utf-8"><img src="https://x/y.png">' },
      }),
    );
    expect(i.takeOver).toBe(true);
  });

  it('does nothing for plain text', () => {
    const i = pasteIntent(transfer({ data: { 'text/plain': 'hello' } }));
    expect(i).toEqual({ files: [], copied: [], takeOver: false });
  });

  it('brings the files of a Comment copied inside Mnemora, and leaves the text to paste', () => {
    const payload = encodePayload([
      {
        sha256: 'ab'.repeat(32),
        name: 'a.png',
        mime: 'image/png',
        size: 1,
        width: null,
        height: null,
        thumb: true,
      },
    ]);
    const i = pasteIntent(
      transfer({ data: { 'text/plain': 'the comment', [ATTACHMENTS_MIME]: payload } }),
    );
    expect(i.takeOver).toBe(false);
    expect(i.copied).toHaveLength(1);
    expect(i.files).toEqual([]);
  });
});

describe('dragHasFiles', () => {
  it('is true only for a drag of files', () => {
    expect(dragHasFiles({ types: ['Files', 'text/uri-list'] })).toBe(true);
    expect(dragHasFiles({ types: ['text/plain'] })).toBe(false);
    expect(dragHasFiles({ types: null })).toBe(false);
  });
});

describe('stopsAndroidPaste', () => {
  const dt = (data: Record<string, string>): TransferLike => ({
    types: Object.keys(data),
    getData: (t) => data[t] ?? '',
  });
  it('stops a paste with no text at all', () => {
    expect(stopsAndroidPaste(dt({}))).toBe(true);
  });
  it('stops a bare content URI as text', () => {
    expect(
      stopsAndroidPaste(
        dt({ 'text/plain': 'content://com.google.android.apps.photos.contentprovider/x/1' }),
      ),
    ).toBe(true);
  });
  it('stops image-only HTML', () => {
    expect(
      stopsAndroidPaste(dt({ 'text/html': '<img src="content://photos/1">', 'text/plain': '' })),
    ).toBe(true);
  });
  it('leaves a typed file:// path to the field, as Kotlin reads only content://', () => {
    expect(stopsAndroidPaste(dt({ 'text/plain': 'file:///sdcard/a.png' }))).toBe(false);
  });
  it('leaves real text and HTML text to the field', () => {
    expect(stopsAndroidPaste(dt({ 'text/plain': 'hello' }))).toBe(false);
    expect(stopsAndroidPaste(dt({ 'text/html': '<p>hi</p><img src="a.png">' }))).toBe(false);
  });
});
