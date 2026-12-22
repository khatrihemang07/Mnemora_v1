<!--
  TaskModalMenu: the desktop Task modal's ⋯ menu, the phone's items (`taskMenuGroups`) in a `Menu`
  280px wide, right-aligned under ⋯ (so it stays inside the modal): a muted "Added on 12 Dec · 12:30"
  heading that cannot be clicked, a hairline, then the Repeating task group (for a
  repeating Task), Won't do, Copy link, Move to…, View history, and after a hairline Delete in the
  danger colour with ⌘⌫. Each group is cut off by a hairline from the one above.
-->
<script lang="ts">
  import type { Component } from 'svelte';
  import Ban from '~icons/lucide/ban';
  import CircleCheck from '~icons/lucide/circle-check';
  import FolderInput from '~icons/lucide/folder-input';
  import History from '~icons/lucide/history';
  import Link from '~icons/lucide/link';
  import Repeat from '~icons/lucide/repeat';
  import SkipForward from '~icons/lucide/skip-forward';
  import Trash2 from '~icons/lucide/trash-2';
  import Menu, { type MenuItem } from '../../lib/ui/Menu.svelte';
  import { type MenuActionId, type MenuInput, taskMenuGroups } from './task-modal';

  interface Props extends MenuInput {
    open: boolean;
    anchor: HTMLElement | null;
    /** "Added on 12 Dec · 12:30". */
    heading: string;
    /** What each action does; the menu closes first. */
    actions: Partial<Record<Exclude<MenuActionId, 'edit'>, () => void>>;
  }
  let { open = $bindable(), anchor, heading, actions, isOpen, repeating, skipTo, subtask }: Props = $props();

  const ICONS: Partial<Record<MenuActionId, Component<{ class?: string }>>> = {
    move: FolderInput,
    'complete-one': CircleCheck,
    skip: SkipForward,
    stop: Repeat,
    wont: Ban,
    copy: Link,
    history: History,
    delete: Trash2,
  };

  const items = $derived<MenuItem[]>(
    taskMenuGroups({ isOpen, repeating, skipTo, subtask }, 'desktop').flatMap((g, gi) =>
      g.items.map((item, i) => ({
        label: item.label,
        icon: ICONS[item.id],
        shortcut: item.shortcut,
        danger: item.danger,
        // The first one too: the heading has a hairline under it.
        separatorBefore: i === 0,
        // Menu closes as this runs; a picker the action opens waits until it has let go of focus.
        onselect: () => queueMicrotask(() => item.id !== 'edit' && actions[item.id]?.()),
      })),
    ),
  );
</script>

<Menu bind:open {anchor} {items} {heading} label="Task actions" side="bottom" align="end" class="w-70" />
