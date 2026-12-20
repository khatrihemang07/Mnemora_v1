import { afterEach, describe, expect, it } from 'vitest';
import { attachmentUrl, setAttachmentUrlResolver } from './url';

const SHA = 'ab'.repeat(32);

afterEach(() => setAttachmentUrlResolver(null));

describe('attachmentUrl', () => {
  it('uses the attachment scheme on Mac and Linux', () => {
    expect(attachmentUrl(SHA, false, 'macos')).toBe(`attachment://localhost/${SHA}`);
    expect(attachmentUrl(SHA, true, 'linux')).toBe(`attachment://localhost/${SHA}.thumb`);
  });

  it('uses the http form on Android and Windows', () => {
    expect(attachmentUrl(SHA, true, 'android')).toBe(`http://attachment.localhost/${SHA}.thumb`);
    expect(attachmentUrl(SHA, false, 'windows')).toBe(`http://attachment.localhost/${SHA}`);
  });

  it("answers with the mock's own URL when it has one", () => {
    setAttachmentUrlResolver((sha, thumb) =>
      sha === SHA ? `blob:x/${thumb ? 't' : 'f'}` : undefined,
    );
    expect(attachmentUrl(SHA, true, 'macos')).toBe('blob:x/t');
    expect(attachmentUrl('cd'.repeat(32), true, 'macos')).toContain('attachment://');
  });
});
