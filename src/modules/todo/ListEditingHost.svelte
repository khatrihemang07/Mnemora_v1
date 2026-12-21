<!--
  ListEditingHost: the Menu (Rename, Emoji…, Delete list…), emoji picker and delete Dialog that
  belong to a `ListEditing`, shared by the phone's Lists sheet and the desktop Lists menu. `lists`
  are all the Lists (the Dialog offers the others as a place to move Tasks); `emojiAnchor` is the
  element the picker hangs off, or none on a phone.
-->
<script lang="ts">
  import type { ListEntry } from '../../lib/ipc/bindings';
  import { useSpellcheck } from '../../lib/settings/spellcheck';
  import EmojiPicker from '../../lib/ui/EmojiPicker.svelte';
  import Menu from '../../lib/ui/Menu.svelte';
  import DeleteListDialog from './DeleteListDialog.svelte';
  import { deleteListWithUndo } from './list-actions';
  import type { ListEditing } from './list-editing.svelte';

  interface Props {
    editing: ListEditing;
    lists: ListEntry[];
    emojiAnchor?: HTMLElement | null;
    /** Beside the anchor instead of below it, so the rows under it stay visible. */
    emojiSide?: 'right' | 'bottom';
    /** Opens the List menu beside its row (to the right, or the left when there is no room). */
    menuBeside?: boolean;
  }
  let { editing, lists, emojiAnchor = null, emojiSide = 'bottom', menuBeside = false }: Props = $props();

  const spellcheck = useSpellcheck();
</script>

<Menu bind:open={editing.menuOpen} anchor={editing.menu?.anchor ?? null} items={editing.items} label="List actions" returnFocus={editing.menu?.beside ?? null} beside={menuBeside ? (editing.menu?.beside ?? null) : null} side={menuBeside ? 'right' : 'bottom'} edge={16} />
<EmojiPicker
  spellcheck={spellcheck.on}
  bind:open={editing.emojiOpen}
  anchor={emojiAnchor}
  side={emojiSide}
  edge={16}
  value={editing.emojiFor?.list.emoji ?? null}
  onpick={(emoji) => editing.pickEmoji(emoji)}
/>
<DeleteListDialog
  entry={editing.deleting}
  others={lists.filter((e) => e.list.id !== editing.deleting?.list.id).map((e) => e.list)}
  onclose={() => (editing.deleting = null)}
  onconfirm={(choice, targetName) => {
    const entry = editing.deleting;
    editing.deleting = null;
    if (entry) void deleteListWithUndo(entry, choice, targetName);
  }}
/>
