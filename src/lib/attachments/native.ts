/**
 * The desktop version of the Adapter: the system file dialogs, files copied in Finder, Copy as an
 * image or a file, and Save to… . Each call is a Rust command (`src-tauri/src/native_files.rs`);
 * what a command cannot do (Copy of text with files) stays on the web version, which is passed in.
 */
import { startDrag } from '@crabnebula/tauri-plugin-drag';
import { commands, type PickedFile } from '../ipc/bindings';
import { unwrap } from '../ipc/unwrap';
import type { Adapter, FileSource } from './adapter';
import { FILE_ICON } from './file-icon';
import { isImage } from './format';

const pathSource = (f: PickedFile): FileSource => ({
  kind: 'path',
  path: f.path,
  name: f.name,
  size: f.size,
});

/** A path from a drop, which carries no size: the import measures it. */
export const dropSource = (path: string): FileSource => ({
  kind: 'path',
  path,
  name: path.split(/[\\/]/).pop() || path,
  size: null,
});

/** What the desktop shell adds over `web`. Files copied in Finder only exist on macOS. */
export function createDesktopAdapter(web: Adapter, mac: boolean): Adapter {
  const clipboardPaths = async () =>
    (await unwrap(commands.nativeClipboardFiles())).map(pathSource);
  return {
    ...web,
    async pickFiles(kind) {
      // Photos and Camera are the phone's entries; a desktop only ever asks for any file.
      if (kind !== 'any') return web.pickFiles(kind);
      return (await commands.nativePickFiles()).map(pathSource);
    },
    copyAttachment: mac
      ? async (file) => {
          await unwrap(commands.nativeCopyAttachment(file.sha256, isImage(file.mime)));
        }
      : web.copyAttachment,
    async readClipboardFiles() {
      if (!mac) return web.readClipboardFiles();
      // Finder files and pictures are all the pasteboard can hold as files; the web read would
      // only raise WebKit's own Paste prompt.
      return { files: await clipboardPaths() };
    },
    readPastedPaths: mac ? clipboardPaths : undefined,
    async saveAttachment(file) {
      await unwrap(commands.nativeSaveAttachment(file.sha256));
    },
    async dragOut(file) {
      if (!file.file_present) return;
      const source = await unwrap(commands.attachmentDragPath(file.sha256));
      await startDrag({ item: [source.path], icon: source.icon ?? FILE_ICON, mode: 'copy' });
    },
    shareAttachment: () => Promise.reject(new Error('Sharing is not available here')),
  };
}
