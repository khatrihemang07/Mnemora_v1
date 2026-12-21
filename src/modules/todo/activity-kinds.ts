import type { Component } from 'svelte';
import ArrowUpDown from '~icons/lucide/arrow-up-down';
import Calendar from '~icons/lucide/calendar';
import Circle from '~icons/lucide/circle';
import CircleCheck from '~icons/lucide/circle-check';
import CircleX from '~icons/lucide/circle-x';
import Combine from '~icons/lucide/combine';
import FileMinus from '~icons/lucide/file-minus';
import Flag from '~icons/lucide/flag';
import FolderInput from '~icons/lucide/folder-input';
import IndentIncrease from '~icons/lucide/indent-increase';
import ListPlus from '~icons/lucide/list-plus';
import ListTree from '~icons/lucide/list-tree';
import MessageSquareText from '~icons/lucide/message-square-text';
import MessageSquareX from '~icons/lucide/message-square-x';
import Paperclip from '~icons/lucide/paperclip';
import Pencil from '~icons/lucide/pencil';
import Plus from '~icons/lucide/plus';
import Repeat from '~icons/lucide/repeat';
import SkipForward from '~icons/lucide/skip-forward';
import Trash2 from '~icons/lucide/trash-2';
import Undo2 from '~icons/lucide/undo-2';
import { commands } from '../../lib/ipc/bindings';
import { unwrap } from '../../lib/ipc/unwrap';
import type { ModuleManifest } from '../../lib/router';

type Icon = Component<{ class?: string }>;

/** The glyph of each kind of Activity row Todo writes (Tasks, Comments and Lists). */
export const todoActivityKinds: Record<string, Icon> = {
  created: Plus,
  edited: Pencil,
  done: CircleCheck,
  wont: CircleX,
  skipped: SkipForward,
  reopened: Circle,
  moved: FolderInput,
  due: Calendar,
  priority: Flag,
  repeat: Repeat,
  commented: MessageSquareText,
  comment_edited: MessageSquareText,
  comment_deleted: MessageSquareX,
  // "Attached photo.jpg" and "Removed photo.jpg": Attachments' rows on the Task a Comment or its notes belong to.
  attached: Paperclip,
  attachment_removed: FileMinus,
  deleted: Trash2,
  restored: Undo2,
  reordered: ArrowUpDown,
  // "Added sub-task to Trip", "Moved under Chores" / "Moved out of Chores". A cascade is the parent's
  // own `done` or `wont` row ("Done with 3 sub-tasks"), so it wears those glyphs.
  subtask_added: ListTree,
  subtask_moved: IndentIncrease,
  list_created: ListPlus,
  list_renamed: Pencil,
  list_merged: Combine,
  list_deleted: Trash2,
  list_restored: Undo2,
};

/**
 * A deleted Task comes back through Todo's own restore command. A List needs the record of what its
 * deletion did, which only the undo toast holds, so it is not offered here.
 */
export const todoActivityRestore: NonNullable<ModuleManifest['activityRestore']> = {
  entities: ['task'],
  run: async (item) => {
    await unwrap(commands.todoTaskRestore(item.id, null));
  },
};
