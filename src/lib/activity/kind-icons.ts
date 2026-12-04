import type { Component } from 'svelte';
import ArrowUpDown from '~icons/lucide/arrow-up-down';
import Bookmark from '~icons/lucide/bookmark';
import BookmarkMinus from '~icons/lucide/bookmark-minus';
import BookmarkPlus from '~icons/lucide/bookmark-plus';
import Calendar from '~icons/lucide/calendar';
import Check from '~icons/lucide/check';
import CheckCheck from '~icons/lucide/check-check';
import Circle from '~icons/lucide/circle';
import CircleCheck from '~icons/lucide/circle-check';
import CircleX from '~icons/lucide/circle-x';
import Combine from '~icons/lucide/combine';
import Flag from '~icons/lucide/flag';
import FolderInput from '~icons/lucide/folder-input';
import GitBranch from '~icons/lucide/git-branch';
import GitMerge from '~icons/lucide/git-merge';
import History from '~icons/lucide/history';
import Layers from '~icons/lucide/layers';
import ListPlus from '~icons/lucide/list-plus';
import MessageSquare from '~icons/lucide/message-square';
import MessageSquareText from '~icons/lucide/message-square-text';
import MessageSquareX from '~icons/lucide/message-square-x';
import NotebookPen from '~icons/lucide/notebook-pen';
import PenLine from '~icons/lucide/pen-line';
import Pencil from '~icons/lucide/pencil';
import Plus from '~icons/lucide/plus';
import Repeat from '~icons/lucide/repeat';
import Settings from '~icons/lucide/settings';
import SkipForward from '~icons/lucide/skip-forward';
import Sparkles from '~icons/lucide/sparkles';
import SquareCheckBig from '~icons/lucide/square-check-big';
import Trash2 from '~icons/lucide/trash-2';
import Undo2 from '~icons/lucide/undo-2';

type Icon = Component<{ class?: string }>;

/** The glyph of each kind of row (docs/design/activity-prototype.html); a kind it does not know reads as History. */
const KINDS: Record<string, Icon> = {
  written: PenLine,
  edited: Pencil,
  moved: FolderInput,
  deleted: Trash2,
  restored: Undo2,
  created: Plus,
  done: CircleCheck,
  wont: CircleX,
  skipped: SkipForward,
  reopened: Circle,
  due: Calendar,
  priority: Flag,
  repeat: Repeat,
  commented: MessageSquareText,
  comment_edited: MessageSquareText,
  comment_deleted: MessageSquareX,
  reordered: ArrowUpDown,
  list_created: ListPlus,
  list_renamed: Pencil,
  list_merged: Combine,
  list_deleted: Trash2,
  list_restored: Undo2,
  asked: MessageSquare,
  conversation_renamed: Pencil,
  conversation_deleted: Trash2,
  branched: GitBranch,
  saved_question_added: BookmarkPlus,
  saved_question_edited: Bookmark,
  saved_question_removed: BookmarkMinus,
  conflict: GitMerge,
  conflict_resolved: Check,
  auto_resolved: CheckCheck,
  settings: Settings,
};

/** The glyph of a Module's tile in a History. */
const MODULES: Record<string, Icon> = {
  journal: NotebookPen,
  todo: SquareCheckBig,
  ai: Sparkles,
  settings: Settings,
};

export const kindIcon = (kind: string): Icon => KINDS[kind] ?? History;
export const moduleIcon = (module: string): Icon => MODULES[module] ?? History;

/** The glyph of a folded burst. */
export const BurstIcon: Icon = Layers;
