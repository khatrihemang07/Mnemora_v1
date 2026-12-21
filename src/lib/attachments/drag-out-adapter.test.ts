import { beforeEach, describe, expect, it, vi } from 'vitest';
import type { Attachment } from '../ipc/bindings';

const desktop = vi.hoisted(() => ({ dragOut: vi.fn() }));
vi.mock('../platform', () => ({
  inTauriWindow: () => true,
  isMac: true,
  isMobileOs: false,
  os: 'macos',
}));
vi.mock('./native', () => ({ createDesktopAdapter: (web: object) => ({ ...web, ...desktop }) }));

const file = { sha256: 'ab'.repeat(32), name: 'x.png', mime: 'image/png' } as Attachment;

beforeEach(() => vi.clearAllMocks());

describe('dragOut', () => {
  it('starts the drag for a file that is here', async () => {
    const { dragOut } = await import('./adapter');
    expect(await dragOut({ ...file, file_present: true })).toBe(true);
    expect(desktop.dragOut).toHaveBeenCalledOnce();
  });

  it('does nothing for a file that has not arrived', async () => {
    const { dragOut } = await import('./adapter');
    expect(await dragOut({ ...file, file_present: false })).toBe(false);
    expect(desktop.dragOut).not.toHaveBeenCalled();
  });
});
