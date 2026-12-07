import { tick } from 'svelte';
import Pencil from '~icons/lucide/pencil';
import Smile from '~icons/lucide/smile';
import Trash2 from '~icons/lucide/trash-2';
import type { ListEntry } from '../../lib/ipc/bindings';
import type { MenuAnchor, MenuItem } from '../../lib/ui/Menu.svelte';
import { notifyError } from '../../lib/ui/toast';
import { deleteListWithUndo } from './list-actions';
import { invalidateTodo, renameList, setListEmoji } from './queries';

/** What differs between the places that edit Lists (the phone's Lists sheet, the desktop Lists menu). */
export interface ListEditingHooks {
  /** Rename was picked: runs right after the field is shown (the sheet focuses it inside the tap). */
  onrenameshown?: () => void;
  /** Delete list… was picked, before it deletes or asks (the sheet closes first, so a Dialog is not behind it). */
  beforeDelete?: () => void;
  /** A rename was saved (the sheet drops the focus ring). */
  onrenamed?: () => void;
}

/**
 * Editing one List at a time: its right-click or long-press menu (Rename, Emoji…, Delete list…),
 * the inline rename, the emoji picker and the delete Dialog. The state lives here and
 * `ListEditingHost` draws the Menu, picker and Dialog from it; the caller draws the rows and the
 * rename field (`renaming` says which row).
 */
export class ListEditing {
  menu = $state<{ entry: ListEntry; anchor: MenuAnchor; beside: HTMLElement | null } | null>(null);
  menuOpen = $state(false);
  renaming = $state<string | null>(null);
  emojiFor = $state<ListEntry | null>(null);
  emojiOpen = $state(false);
  deleting = $state<ListEntry | null>(null);

  readonly #hooks: ListEditingHooks;

  constructor(hooks: ListEditingHooks = {}) {
    this.#hooks = hooks;
  }

  /** Opens the List's menu at a point, or beside `beside` (the row) when given. */
  openMenu(entry: ListEntry, x: number, y: number, beside?: HTMLElement | null) {
    this.menu = { entry, anchor: { x, y }, beside: beside ?? null };
    this.menuOpen = true;
  }

  get items(): MenuItem[] {
    const entry = this.menu?.entry;
    if (!entry) return [];
    return [
      {
        label: 'Rename',
        icon: Pencil,
        onselect: () => {
          this.renaming = entry.list.id;
          this.#hooks.onrenameshown?.();
        },
      },
      {
        label: 'Emoji…',
        icon: Smile,
        onselect: () => {
          this.emojiFor = entry;
          // The menu hands focus back as it closes; open the picker after that.
          void tick().then(() => (this.emojiOpen = true));
        },
      },
      {
        label: 'Delete list…',
        icon: Trash2,
        danger: true,
        separatorBefore: true,
        onselect: () => this.requestDelete(entry),
      },
    ];
  }

  /** An empty List goes at once with Undo; one with Tasks asks first. */
  requestDelete(entry: ListEntry) {
    this.#hooks.beforeDelete?.();
    if (entry.task_count === 0) {
      void deleteListWithUndo(entry, { kind: 'delete_tasks' });
      return;
    }
    this.deleting = entry;
  }

  async rename(id: string, name: string) {
    await renameList(id, name);
    await invalidateTodo();
    this.renaming = null;
    this.#hooks.onrenamed?.();
  }

  async pickEmoji(emoji: string | null) {
    const entry = this.emojiFor;
    if (!entry) return;
    try {
      await setListEmoji(entry.list.id, emoji);
    } catch {
      notifyError("Couldn't change the emoji");
    }
    void invalidateTodo();
  }
}
