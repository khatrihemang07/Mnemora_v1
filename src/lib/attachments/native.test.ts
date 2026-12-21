import { beforeEach, describe, expect, it, vi } from 'vitest';
import type { Attachment } from '../ipc/bindings';
import { type Adapter, native, web } from './adapter';
import { type Composer, composerHolding, dragScale, pastePlain, routeNativeDrag } from './dnd';
import { createDesktopAdapter, dropSource } from './native';

const startDrag = vi.hoisted(() => vi.fn());
vi.mock('@crabnebula/tauri-plugin-drag', () => ({ startDrag }));

const commands = vi.hoisted(() => ({
  attachmentDragPath: vi.fn(),
  nativePickFiles: vi.fn(),
  nativeClipboardFiles: vi.fn(),
  nativeCopyAttachment: vi.fn(),
  nativeSaveAttachment: vi.fn(),
}));
vi.mock('../ipc/bindings', () => ({ commands }));

const ok = <T>(data: T) => Promise.resolve({ status: 'ok' as const, data });
const picked = { path: '/a/b.txt', name: 'b.txt', size: 3 };
const file = { sha256: 'ab'.repeat(32), name: 'x.png', mime: 'image/png' } as Attachment;

beforeEach(() => vi.clearAllMocks());

describe('the desktop adapter', () => {
  it('picks files as path sources through the shell dialog', async () => {
    commands.nativePickFiles.mockResolvedValue([picked]);
    const adapter = createDesktopAdapter(web, true);
    expect(await adapter.pickFiles('any')).toEqual([{ kind: 'path', ...picked }]);
  });

  it('leaves the phone entries to the web version', async () => {
    const stub = { ...web, pickFiles: vi.fn(async () => []) } as Adapter;
    await createDesktopAdapter(stub, true).pickFiles('photos');
    expect(stub.pickFiles).toHaveBeenCalledWith('photos');
    expect(commands.nativePickFiles).not.toHaveBeenCalled();
  });

  it('copies an image as an image and any other file as a file', async () => {
    commands.nativeCopyAttachment.mockReturnValue(ok(null));
    const adapter = createDesktopAdapter(web, true);
    await adapter.copyAttachment(file);
    await adapter.copyAttachment({ ...file, mime: 'application/pdf' });
    expect(commands.nativeCopyAttachment.mock.calls.map((c) => c[1])).toEqual([true, false]);
  });

  it('reads files copied in Finder from the pasteboard, never the web clipboard', async () => {
    commands.nativeClipboardFiles.mockReturnValue(ok([picked]));
    const adapter = createDesktopAdapter({ ...web, readClipboardFiles: vi.fn() }, true);
    expect((await adapter.readClipboardFiles()).files).toHaveLength(1);
    expect(await adapter.readPastedPaths?.()).toHaveLength(1);
    expect(adapter.readPastedPaths).toBeDefined();
    expect(createDesktopAdapter(web, false).readPastedPaths).toBeUndefined();
  });

  it('drags a present file out under the exposed copy, with its thumbnail as the drag image', async () => {
    commands.attachmentDragPath.mockReturnValue(
      ok({ path: '/t/open/ab/x.png', icon: '/t/thumb.jpg' }),
    );
    await createDesktopAdapter(web, true).dragOut?.({ ...file, file_present: true });
    expect(commands.attachmentDragPath).toHaveBeenCalledWith(file.sha256);
    expect(startDrag).toHaveBeenCalledWith({
      item: ['/t/open/ab/x.png'],
      icon: '/t/thumb.jpg',
      mode: 'copy',
    });
  });

  it('drags a file with no thumbnail under the generic icon', async () => {
    commands.attachmentDragPath.mockReturnValue(ok({ path: '/t/a.pdf', icon: null }));
    await createDesktopAdapter(web, true).dragOut?.({ ...file, file_present: true });
    expect(startDrag.mock.calls[0]?.[0].icon).toMatch(/^data:image\/png;base64,/);
  });

  it('does not start a drag for a file that has not arrived', async () => {
    await createDesktopAdapter(web, true).dragOut?.({ ...file, file_present: false });
    expect(commands.attachmentDragPath).not.toHaveBeenCalled();
    expect(startDrag).not.toHaveBeenCalled();
  });

  it('has no drag out on the web', () => {
    expect(web.dragOut).toBeUndefined();
  });

  it('saves through the shell and has no Share', async () => {
    commands.nativeSaveAttachment.mockReturnValue(ok(true));
    const adapter = createDesktopAdapter(web, true);
    await adapter.saveAttachment(file);
    expect(commands.nativeSaveAttachment).toHaveBeenCalledWith(file.sha256);
    await expect(adapter.shareAttachment(file)).rejects.toThrow();
  });

  it('names a dropped path and leaves its size to the import', () => {
    expect(dropSource('/Users/me/Pictures/a b.png')).toEqual({
      kind: 'path',
      path: '/Users/me/Pictures/a b.png',
      name: 'a b.png',
      size: null,
    });
    expect(dropSource('C:\\docs\\r.pdf')).toMatchObject({ name: 'r.pdf' });
  });
});

function composer(el: Element, add = vi.fn()): Composer & { add: typeof add; marks: boolean[] } {
  const marks: boolean[] = [];
  return {
    el: el as HTMLElement,
    pending: () => ({ add }) as never,
    mark: (on) => marks.push(on),
    add,
    marks,
  };
}

describe('routing a drop from Finder', () => {
  const target = {} as Element;
  const innerC = composer({ contains: (t: unknown) => t === target } as never);
  const outerC = composer({ contains: (t: unknown) => t === target || t === innerC.el } as never);

  it('picks the innermost composer holding the element', () => {
    expect(composerHolding(target, [outerC, innerC])).toBe(innerC);
    expect(composerHolding({} as Element, [outerC, innerC])).toBeNull();
    expect(composerHolding(null, [outerC])).toBeNull();
  });

  it('outlines the composer under the pointer, then attaches the paths on drop', () => {
    const state: { over: Composer | null } = { over: null };
    const at = () => innerC;
    routeNativeDrag({ type: 'enter', position: { x: 200, y: 100 } }, 2, dropSource, state, at);
    expect(innerC.marks).toEqual([true]);
    routeNativeDrag({ type: 'over', position: { x: 202, y: 100 } }, 2, dropSource, state, at);
    expect(innerC.marks).toEqual([true]);
    routeNativeDrag(
      { type: 'drop', paths: ['/x/a.png'], position: { x: 200, y: 100 } },
      2,
      dropSource,
      state,
      at,
    );
    expect(innerC.marks).toEqual([true, false]);
    expect(innerC.add).toHaveBeenCalledWith([
      { kind: 'path', path: '/x/a.png', name: 'a.png', size: null },
    ]);
  });

  it('turns physical pixels into CSS ones and ignores a drop over nothing', () => {
    const state: { over: Composer | null } = { over: null };
    const at = vi.fn(() => null);
    routeNativeDrag(
      { type: 'drop', paths: ['/x/a.png'], position: { x: 300, y: 150 } },
      3,
      dropSource,
      state,
      at,
    );
    expect(at).toHaveBeenCalledWith(100, 50);
  });

  // Real payload from the macOS Sandbox on a Retina display (devicePixelRatio 2, window 880x800):
  // the pointer was over the Journal composer at CSS (453, 759), and wry reported exactly that.
  it('finds the composer from a real macOS payload, which is already in CSS pixels', () => {
    const state: { over: Composer | null } = { over: null };
    const c = composer({} as never);
    const at = vi.fn((x: number, y: number) => (x === 453 && y === 759 ? c : null));
    routeNativeDrag(
      { type: 'over', position: { x: 453, y: 759 } },
      dragScale(true, 2),
      dropSource,
      state,
      at,
    );
    expect(c.marks).toEqual([true]);
  });

  it('scales by devicePixelRatio only where the shell reports physical pixels', () => {
    expect(dragScale(true, 2)).toBe(1);
    expect(dragScale(false, 1.5)).toBe(1.5);
    expect(dragScale(false, 0)).toBe(1);
  });

  it('clears the outline when the drag leaves', () => {
    const c = composer({} as never);
    const state = { over: c as Composer | null };
    routeNativeDrag({ type: 'leave' }, 1, dropSource, state);
    expect(c.marks).toEqual([false]);
    expect(state.over).toBeNull();
  });
});

describe('adapter selection', () => {
  it('is the web adapter outside a Tauri window', () => {
    expect(native.pickFiles).toBe(web.pickFiles);
    expect(native.readPastedPaths).toBeUndefined();
  });
});

describe('⌘⇧V', () => {
  it('pastes plain text when no composer has the cursor', async () => {
    const plain = vi.fn(async () => {});
    await pastePlain(plain, null);
    expect(plain).toHaveBeenCalledOnce();
  });

  it('attaches the clipboard files to the composer with the cursor and pastes no text', async () => {
    commands.nativeClipboardFiles.mockReturnValue(ok([picked]));
    const plain = vi.fn(async () => {});
    const c = composer({} as never);
    vi.spyOn(native, 'readClipboardFiles').mockResolvedValue({
      files: [{ kind: 'path', ...picked }],
    });
    await pastePlain(plain, c);
    expect(c.add).toHaveBeenCalledOnce();
    expect(plain).not.toHaveBeenCalled();
  });

  /**
   * A document whose native paste does `effect` the moment it is sent: a cancelled, empty `paste`
   * event (what the shell's paste sends the webview), and a change to the field when it landed.
   */
  function pasteDoc(effect: { landed?: boolean; plain?: string }) {
    const exec = vi.fn(() => true);
    const listeners: Record<string, Array<(e: unknown) => void>> = {};
    let onMutation: () => void = () => {};
    let pending = 0;
    vi.stubGlobal(
      'MutationObserver',
      class {
        constructor(cb: () => void) {
          onMutation = cb;
        }
        observe() {}
        disconnect() {}
        takeRecords() {
          return new Array(pending);
        }
      },
    );
    vi.stubGlobal('document', {
      activeElement: { value: 'word' },
      execCommand: exec,
      addEventListener: (name: string, fn: (e: unknown) => void) => {
        listeners[name] = [...(listeners[name] ?? []), fn];
      },
      removeEventListener: () => {},
    });
    const send = async () => {
      const data = { getData: () => effect.plain ?? '' };
      for (const fn of listeners.paste ?? []) fn({ defaultPrevented: true, clipboardData: data });
      if (effect.landed) {
        pending = 1;
        onMutation();
      }
    };
    return { exec, send };
  }

  it('types the clipboard text in when the native paste changes nothing (RTF-only)', async () => {
    vi.spyOn(native, 'readClipboardFiles').mockResolvedValue({ files: [] });
    const { exec, send } = pasteDoc({});
    await pastePlain(send, composer({} as never), async () => 'plain');
    expect(exec).toHaveBeenCalledOnce();
    expect(exec).toHaveBeenCalledWith('insertText', false, 'plain');
    vi.unstubAllGlobals();
  });

  it('does not insert twice when a selection identical to the clipboard is pasted', async () => {
    vi.spyOn(native, 'readClipboardFiles').mockResolvedValue({ files: [] });
    // The paste landed (the field mutated) though its text is the same as before.
    const { exec, send } = pasteDoc({ landed: true });
    await pastePlain(send, composer({} as never), async () => 'word');
    expect(exec).not.toHaveBeenCalled();
    vi.unstubAllGlobals();
  });

  it('does not insert when the paste event carried plain text', async () => {
    vi.spyOn(native, 'readClipboardFiles').mockResolvedValue({ files: [] });
    const { exec, send } = pasteDoc({ plain: 'word' });
    await pastePlain(send, composer({} as never), async () => 'word');
    expect(exec).not.toHaveBeenCalled();
    vi.unstubAllGlobals();
  });
});
