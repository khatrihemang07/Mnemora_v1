import type { Component } from 'svelte';
import Bookmark from '~icons/lucide/bookmark';
import BookmarkMinus from '~icons/lucide/bookmark-minus';
import BookmarkPlus from '~icons/lucide/bookmark-plus';
import GitBranch from '~icons/lucide/git-branch';
import MessageSquare from '~icons/lucide/message-square';
import Pencil from '~icons/lucide/pencil';
import Trash2 from '~icons/lucide/trash-2';
import { commands } from '../../lib/ipc/bindings';
import { unwrap } from '../../lib/ipc/unwrap';
import type { ModuleManifest } from '../../lib/router';

type Icon = Component<{ class?: string }>;

/** The glyph of each kind of Activity row the AI Module writes. */
export const aiActivityKinds: Record<string, Icon> = {
  asked: MessageSquare,
  conversation_renamed: Pencil,
  conversation_deleted: Trash2,
  branched: GitBranch,
  saved_question_added: BookmarkPlus,
  saved_question_edited: Bookmark,
  saved_question_removed: BookmarkMinus,
};

/** A deleted Conversation or Saved question comes back through the AI Module's own restore commands. */
export const aiActivityRestore: NonNullable<ModuleManifest['activityRestore']> = {
  entities: ['conversation', 'saved_question'],
  run: async (item) => {
    if (item.entity === 'conversation') await unwrap(commands.aiConversationRestore(item.id, null));
    else await unwrap(commands.aiSavedRestore(item.id, null));
  },
};
