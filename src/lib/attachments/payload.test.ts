import { describe, expect, it } from 'vitest';
import type { Attachment } from '../ipc/bindings';
import { copiedFiles, decodePayload, encodePayload, stagedOf } from './payload';

const file = (over: Partial<Attachment> = {}): Attachment => ({
  id: 'a1',
  owner_kind: 'comment',
  owner_id: 'c1',
  sha256: 'ab'.repeat(32),
  name: 'shot.png',
  mime: 'image/png',
  size: 1234,
  width: 10,
  height: 20,
  sort_key: 'a',
  created_at: 1,
  updated_at: 1,
  file_present: true,
  thumb_present: true,
  ...over,
});

describe('copy payload', () => {
  it('round-trips the files of a copied Comment', () => {
    const files = copiedFiles([
      file(),
      file({
        sha256: 'cd'.repeat(32),
        name: 'a.pdf',
        mime: 'application/pdf',
        width: null,
        height: null,
        thumb_present: false,
      }),
    ]);
    const back = decodePayload(encodePayload(files));
    expect(back).toEqual(files);
    expect(back[1]).toMatchObject({ name: 'a.pdf', thumb: false, width: null });
  });

  it('turns a copied file back into what a create command takes, with no upload', () => {
    const [copied] = copiedFiles([file()]);
    expect(stagedOf(copied as never)).toEqual({
      sha256: 'ab'.repeat(32),
      name: 'shot.png',
      mime: 'image/png',
      size: 1234,
      width: 10,
      height: 20,
      thumb: true,
    });
  });

  it('reads nothing from anything that is not a payload', () => {
    expect(decodePayload(null)).toEqual([]);
    expect(decodePayload('')).toEqual([]);
    expect(decodePayload('not json')).toEqual([]);
    expect(decodePayload('{"files":"x"}')).toEqual([]);
    expect(
      decodePayload(
        `{"files":[1,null,{"sha256":"zz","name":"a"},{"sha256":"${'ab'.repeat(32)}"}]}`,
      ),
    ).toEqual([]);
  });

  it('fills in what an older payload left out', () => {
    const raw = JSON.stringify({ files: [{ sha256: 'ab'.repeat(32), name: 'x' }] });
    expect(decodePayload(raw)).toEqual([
      {
        sha256: 'ab'.repeat(32),
        name: 'x',
        mime: 'application/octet-stream',
        size: 0,
        width: null,
        height: null,
        thumb: false,
      },
    ]);
  });
});
