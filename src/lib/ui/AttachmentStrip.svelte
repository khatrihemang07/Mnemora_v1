<!--
  AttachmentStrip: the files of a Comment, an Entry or Task notes, under their text. Image
  thumbnails first (rounded squares), then file chips (icon · name · size). A tap or click opens
  the file in the system's app; right-click on a Mac and long-press on a phone open a menu: Copy ·
  Share (phone) or Show in Finder (Mac) · Save to… · Remove (Remove with Undo, unless `onremove`
  is given). A file that has not arrived from the other device yet shows its thumbnail with a cloud
  badge, or a greyed chip, and a tap says when it arrives. It loads its own files (`ownerKind`,
  `ownerId`; every strip on a screen shares one request), or shows `items` the host already has.
  `inline` draws images as pictures among the words, at their own shape (at most 290px tall), their
  box held before they load. `onremove` is the editing look: every file gets a ✕ and the host decides what removal means
  (nothing is removed until Save); `hidden` lists ids the host has taken out. `limit` shows that
  many thumbnails with "+N" for the rest (the Comments fold).
-->
<script lang="ts">
  import Copy from '~icons/lucide/copy';
  import Download from '~icons/lucide/download';
  import FolderSearch from '~icons/lucide/folder-search';
  import Share2 from '~icons/lucide/share-2';
  import Trash2 from '~icons/lucide/trash-2';
  import {
    copyOne,
    dragOutOne,
    openAttachment,
    removeWithUndo,
    revealAttachment,
    saveOne,
    shareOne,
  } from '../attachments/actions';
  import { createDragGesture } from '../attachments/drag-out';
  import { inlineImageBox, isImage } from '../attachments/format';
  import { type OwnerKind, useOwnerAttachments } from '../attachments/load';
  import { attachmentUrl } from '../attachments/url';
  import type { Attachment } from '../ipc/bindings';
  import { LongPress } from '../long-press';
  import { claimGesture } from '../pager-guard';
  import { isMac } from '../platform';
  import { viewport } from '../viewport.svelte';
  import AttachmentChip from './AttachmentChip.svelte';
  import AttachmentThumb from './AttachmentThumb.svelte';
  import Menu, { type MenuAnchor, type MenuItem } from './Menu.svelte';

  interface Props {
    ownerKind: OwnerKind;
    ownerId: string | null;
    /** Files the host already holds, instead of loading them. */
    items?: Attachment[];
    hidden?: ReadonlySet<string>;
    onremove?: (file: Attachment) => void;
    limit?: number;
    inline?: boolean;
    class?: string;
  }
  let { ownerKind, ownerId, items, hidden, onremove, limit, inline = false, class: cls = '' }: Props = $props();

  const loaded = useOwnerAttachments(() => ({ kind: ownerKind, id: items ? null : ownerId }));
  const all = $derived((items ?? loaded.data ?? []).filter((f) => !hidden?.has(f.id)));
  const images = $derived(all.filter((f) => isImage(f.mime)));
  const files = $derived(all.filter((f) => !isImage(f.mime)));
  const shown = $derived(limit === undefined ? images : images.slice(0, limit));
  const more = $derived(limit === undefined ? 0 : images.length - shown.length);

  let root = $state<HTMLElement | null>(null);
  let menuFor = $state.raw<Attachment | null>(null);
  let menuAnchor = $state.raw<MenuAnchor | null>(null);
  let menuOpen = $state(false);

  function openMenu(file: Attachment, anchor: MenuAnchor) {
    menuFor = file;
    menuAnchor = anchor;
    menuOpen = true;
  }

  let pressed: Attachment | null = null;
  const press = new LongPress({
    onpress: (x, y) => {
      claimGesture(root);
      if (pressed) openMenu(pressed, { x, y });
    },
  });
  const dragGesture = createDragGesture();
  const touchLike = (e: PointerEvent) => e.pointerType === 'touch' || e.pointerType === 'pen';

  /** A press ended or was cancelled: the long-press timer and the drag gesture both stop. */
  function endPress() {
    press.cancel();
    dragGesture.end();
  }

  /** The handlers every file shares: right-click, long-press, and a click that a long-press does not count. */
  function gestures(file: Attachment) {
    return {
      onclick: () => {
        if (press.consume()) return;
        void openAttachment(file);
      },
      oncontextmenu: (e: MouseEvent) => {
        e.preventDefault();
        e.stopPropagation();
        openMenu(file, e.clientX === 0 && e.clientY === 0 ? (e.currentTarget as HTMLElement) : { x: e.clientX, y: e.clientY });
      },
      onpointerdown: (e: PointerEvent) => {
        if (!touchLike(e)) {
          if (file.file_present) dragGesture.down(e);
          return;
        }
        // The row around the strip has a long-press menu of its own: this one is for the file.
        e.stopPropagation();
        pressed = file;
        press.start(e.clientX, e.clientY);
      },
      onpointermove: (e: PointerEvent) => {
        if (touchLike(e)) press.move(e.clientX, e.clientY);
        else if (dragGesture.move(e)) void dragOutOne(file);
      },
      onpointerup: endPress,
      onpointercancel: endPress,
    };
  }

  const actions: MenuItem[] = $derived.by(() => {
    const file = menuFor;
    if (!file) return [];
    const here = file.file_present;
    const list: MenuItem[] = [
      { label: 'Copy', icon: Copy, disabled: !here, onselect: () => void copyOne(file) },
      viewport.isPhone
        ? { label: 'Share', icon: Share2, disabled: !here, onselect: () => void shareOne(file) }
        : {
            label: isMac ? 'Show in Finder' : 'Show in folder',
            icon: FolderSearch,
            disabled: !here,
            onselect: () => void revealAttachment(file),
          },
      { label: 'Save to…', icon: Download, disabled: !here, onselect: () => void saveOne(file) },
    ];
    if (!onremove) {
      list.push({
        label: 'Remove',
        icon: Trash2,
        danger: true,
        separatorBefore: true,
        onselect: () => void removeWithUndo(file, ownerKind),
      });
    }
    return list;
  });
</script>

{#if all.length > 0}
  <div bind:this={root} data-attachments class="flex flex-col gap-2 {cls}">
    {#if shown.length > 0}
      <div class="flex flex-wrap gap-2">
        {#each shown as file (file.id)}
          <AttachmentThumb
            src={file.thumb_present ? attachmentUrl(file.sha256, true) : null}
            name={file.name}
            arrived={file.file_present}
            onremove={onremove ? () => onremove(file) : undefined}
            natural={inline ? inlineImageBox(file.width, file.height) : undefined}
            {...gestures(file)}
          />
        {/each}
        {#if more > 0}
          <span class="grid size-16 place-items-center rounded-md border border-line bg-surface-2 text-sm text-muted tabular-nums">
            +{more}
          </span>
        {/if}
      </div>
    {/if}
    {#if files.length > 0}
      <div class="flex flex-wrap gap-2">
        {#each files as file (file.id)}
          <AttachmentChip
            name={file.name}
            mime={file.mime}
            size={file.size}
            arrived={file.file_present}
            onremove={onremove ? () => onremove(file) : undefined}
            {...gestures(file)}
          />
        {/each}
      </div>
    {/if}
  </div>
  <Menu bind:open={menuOpen} anchor={menuAnchor} items={actions} label="File actions" returnFocus={root} />
{/if}
