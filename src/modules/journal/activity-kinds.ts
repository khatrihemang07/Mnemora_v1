import type { Component } from 'svelte';
import FileMinus from '~icons/lucide/file-minus';
import FolderInput from '~icons/lucide/folder-input';
import Paperclip from '~icons/lucide/paperclip';
import PenLine from '~icons/lucide/pen-line';
import Pencil from '~icons/lucide/pencil';
import Trash2 from '~icons/lucide/trash-2';
import Undo2 from '~icons/lucide/undo-2';
import { commands } from '../../lib/ipc/bindings';
import { unwrap } from '../../lib/ipc/unwrap';
import type { ModuleManifest } from '../../lib/router';

type Icon = Component<{ class?: string }>;

/** The glyph of each kind of Activity row the Journal writes. */
export const journalActivityKinds: Record<string, Icon> = {
  written: PenLine,
  edited: Pencil,
  moved: FolderInput,
  deleted: Trash2,
  restored: Undo2,
  // Attachments' rows on an Entry: "Attached photo.jpg", "Removed photo.jpg".
  attached: Paperclip,
  attachment_removed: FileMinus,
};

/** A deleted Entry comes back through the Journal's own restore command. */
export const journalActivityRestore: NonNullable<ModuleManifest['activityRestore']> = {
  entities: ['entry'],
  run: async (item) => {
    await unwrap(commands.journalEntryRestore(item.id, null));
  },
};
