import { type Attachment, commands } from '../ipc/bindings';
import { queryClient } from '../ipc/query-client';
import { IpcError, unwrap } from '../ipc/unwrap';
import { MINOR_MS, notify, notifyError, notifyUndo } from '../ui/toast';
import {
  copyAttachment,
  dragOut,
  openInSystemApp,
  saveAttachment,
  shareAttachment,
} from './adapter';
import { OWNER_MODULE, type OwnerKind } from './load';

const reason = (e: unknown, fallback: string) => (e instanceof IpcError ? e.message : fallback);

/** Reloads what shows the files of this kind of owner (the Module's own key covers everything). */
export const invalidateOwner = (kind: OwnerKind) =>
  queryClient.invalidateQueries({ queryKey: [OWNER_MODULE[kind]] });

/** "your other device" unless exactly one device is paired, then its name. */
export async function peerWords(): Promise<string> {
  try {
    const { peers } = await unwrap(commands.syncDevices());
    return peers.length === 1 && peers[0] ? peers[0].name : 'your other device';
  } catch {
    return 'your other device';
  }
}

/** A tap or click: opens the file in the system's app, or says when a file still on its way will be here. */
export async function openAttachment(file: Attachment): Promise<void> {
  if (!file.file_present) {
    notify(`Arrives when ${await peerWords()} syncs`);
    return;
  }
  try {
    // The phone opens it through Android (a content:// URI), the desktop through Rust.
    if (!(await openInSystemApp(file))) {
      // The desktop shows a file that could run in the file manager instead of launching it.
      const opened = await unwrap(commands.attachmentOpen(file.sha256));
      if (opened === 'shown') notify('Shown in Finder');
    }
  } catch (e) {
    notifyError(reason(e, "Couldn't open the file"), MINOR_MS);
  }
}

export async function revealAttachment(file: Attachment): Promise<void> {
  try {
    await unwrap(commands.attachmentReveal(file.sha256));
  } catch (e) {
    notifyError(reason(e, "Couldn't show the file"), MINOR_MS);
  }
}

export async function copyOne(file: Attachment): Promise<void> {
  try {
    await copyAttachment(file);
    notify('Copied');
  } catch {
    notifyError("Couldn't copy the file", MINOR_MS);
  }
}

/** Drags a file out of the window to Finder. Quiet where it cannot (web, phone) or the file is not here. */
export async function dragOutOne(file: Attachment): Promise<void> {
  try {
    await dragOut(file);
  } catch {
    notifyError("Couldn't drag the file out", MINOR_MS);
  }
}

export async function saveOne(file: Attachment): Promise<void> {
  try {
    await saveAttachment(file);
  } catch {
    notifyError("Couldn't save the file", MINOR_MS);
  }
}

export async function shareOne(file: Attachment): Promise<void> {
  try {
    await shareAttachment(file);
  } catch {
    notifyError("Couldn't share the file", MINOR_MS);
  }
}

/** Takes one file off its owner at once, with Undo. */
export async function removeWithUndo(file: Attachment, kind: OwnerKind): Promise<void> {
  try {
    await unwrap(commands.attachmentRemove(file.id));
  } catch (e) {
    notifyError(reason(e, "Couldn't remove the file"));
    return;
  } finally {
    void invalidateOwner(kind);
  }
  notifyUndo(`Removed ${file.name}`, () => {
    unwrap(commands.attachmentRestore(file.id, true))
      .catch(() => notifyError("Couldn't bring the file back"))
      .finally(() => void invalidateOwner(kind));
  });
}
