import { afterEach, describe, expect, it, vi } from 'vitest';
import { openExternal, setInternalLinkOpener } from './open-external';

describe('openExternal', () => {
  afterEach(() => {
    setInternalLinkOpener(null);
    vi.unstubAllGlobals();
  });

  it('follows mnemora: links in the app, never the browser', async () => {
    const open = vi.fn();
    const win = vi.fn();
    vi.stubGlobal('window', { open: win });
    setInternalLinkOpener(open);
    await openExternal('mnemora://ai?reflection=day-2026-12-16');
    expect(open).toHaveBeenCalledWith('mnemora://ai?reflection=day-2026-12-16');
    expect(win).not.toHaveBeenCalled();
  });
});
