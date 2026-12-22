<!--
  Menu: a list of actions that opens beside a button or at a point (right-click, long-press). One
  Component for both, controlled: the caller owns `open` and says where with `anchor` (an element or
  a screen point). Bits UI gives arrow keys, typeahead, Esc and outside-click. Dismissing returns
  focus to the anchor element (or `returnFocus`); picking an item leaves focus to whatever the action opens
  (unless `restoreOnPick`, for a choice that opens nothing).
  It is marked `data-editor-popup`, so picking from it never counts as a click outside an open editor.
  On Mac and web the surface is `bg-menu` (a step lighter than a dialog) and a shortcut is plain grey
  text; `align="end"` right-aligns the menu to its button, and `class` sets its width.
  An optional `heading` names a choice menu ("Sort Lists by"); `checked` ticks the current choice.
  With `pickByKey`, pressing an item's `shortcut` key while the menu is open picks it.
-->
<script lang="ts" module>
  import type { Component } from 'svelte';

  export interface MenuItem {
    label: string;
    icon?: Component<{ class?: string }>;
    /** A hint such as `⌫`, shown at the right edge. */
    shortcut?: string;
    /** Red: for destructive actions. */
    danger?: boolean;
    /** A colour class for the icon, e.g. `text-danger` (ignored when `danger`). */
    iconClass?: string;
    /** Marks the current choice with a tick at the right edge. */
    checked?: boolean;
    /** Shown but not available yet. */
    disabled?: boolean;
    /** Draws a hairline above the item. */
    separatorBefore?: boolean;
    onselect: () => void;
  }

  /** What the menu hangs off: a button, or a point on the screen. */
  export type MenuAnchor = HTMLElement | { x: number; y: number };
</script>

<script lang="ts">
  import { DropdownMenu } from 'bits-ui';
  import Check from '~icons/lucide/check';
  import { closeOnBack } from '../router/back-button.svelte';
  import { untrack } from 'svelte';
  import { viewport } from '../viewport.svelte';
  import { openSheets } from './sheet-open.svelte';
  import { itemForKey } from './menu-keys';
  import { afterRelease } from './pointer-held';

  interface Props {
    open: boolean;
    anchor: MenuAnchor | null;
    items: MenuItem[];
    /** Names the menu for screen readers. */
    label: string;
    /** A small title above the items, for a menu that picks one of several. */
    heading?: string;
    side?: 'top' | 'bottom' | 'right' | 'left';
    align?: 'start' | 'end';
    /** Extra classes for the menu's card (its width). */
    class?: string;
    /** Least distance kept from the window edge. */
    edge?: number;
    /** Positions the menu against this element (to its `side`) while `anchor` still says where focus returns. */
    beside?: HTMLElement | null;
    /** Where focus goes on dismissal when the anchor is a point rather than an element. */
    returnFocus?: HTMLElement | null;
    /** The items' shortcuts work inside the menu; otherwise they are only hints. */
    pickByKey?: boolean;
    /** Keeps the shortcuts working without drawing them. */
    hideShortcuts?: boolean;
    /** A choice menu (a sort, a grouping): picking leaves nothing else to take focus, so it goes back to the anchor. */
    restoreOnPick?: boolean;
  }
  let {
    open = $bindable(),
    anchor,
    items,
    label,
    heading,
    side = 'bottom',
    align = 'start',
    class: cls = '',
    edge = 8,
    beside = null,
    returnFocus = null,
    pickByKey = false,
    hideShortcuts = false,
    restoreOnPick = false,
  }: Props = $props();

  closeOnBack(() => open, () => (open = false));

  // On a phone a menu covers the bottom where toasts sit: they move to the top while it is open.
  $effect(() => {
    if (!open || !viewport.isPhone) return;
    untrack(() => (openSheets.count += 1));
    return () => {
      openSheets.count -= 1;
    };
  });

  let picked = false;

  // A menu opened by a long-press appears under a finger that is still down; that finger's release
  // (and the click after it) must neither pick an item nor count as a tap outside.
  let settled = $state(true);
  $effect(() => {
    if (!open) return;
    settled = false;
    return afterRelease(() => (settled = true));
  });

  // Bits positions against anything that can measure itself; a point is a zero-size rectangle.
  const measurable = $derived(
    beside ??
      (anchor === null
      ? null
      : anchor instanceof HTMLElement
        ? anchor
        : {
            getBoundingClientRect: () =>
              DOMRect.fromRect({ x: anchor.x, y: anchor.y, width: 0, height: 0 }),
          }),
  );

  function onkeydown(e: KeyboardEvent) {
    const item = pickByKey ? itemForKey(items, e) : null;
    if (!item) return;
    // Handled here: neither the menu's typeahead nor the page's keys see it.
    e.preventDefault();
    picked = true;
    open = false;
    item.onselect();
  }

  function onCloseAutoFocus(e: Event) {
    e.preventDefault();
    if ((!picked || restoreOnPick) && !viewport.isPhone) (anchor instanceof HTMLElement ? anchor : returnFocus)?.focus();
    picked = false;
  }
</script>

<DropdownMenu.Root bind:open>
  <DropdownMenu.Portal>
    <DropdownMenu.Content
      customAnchor={measurable}
      {side}
      {align}
      sideOffset={4}
      collisionPadding={edge}
      aria-label={label}
      data-bare
      data-editor-popup
      {onCloseAutoFocus}
      {onkeydown}
      onInteractOutside={(e) => !settled && e.preventDefault()}
      class="z-50 min-w-48 max-w-[calc(100vw-1rem)] rounded-md bg-pop p-1.25 text-sm leading-normal shadow-pop outline-none desktop:bg-menu {cls}"
    >
      {#if heading}
        <div class="truncate px-2.5 pt-1 pb-1.5 text-xs font-medium text-faint">{heading}</div>
      {/if}
      {#each items as item (item.label)}
        {#if item.separatorBefore}
          <!-- --line nearly matches --pop in dark themes, so the divider is drawn from the ink colour. -->
          <DropdownMenu.Separator class="my-1 h-px bg-[color-mix(in_oklch,var(--ink)_12%,transparent)]" />
        {/if}
        <DropdownMenu.Item
          textValue={item.label}
          disabled={item.disabled}
          onSelect={(e) => {
            if (!settled) return e.preventDefault();
            picked = true;
            item.onselect();
          }}
          class="flex min-h-9 phone:min-h-11 cursor-pointer items-center gap-2.5 rounded-sm px-2.5 py-1.5 select-none data-highlighted:bg-hover data-disabled:cursor-default data-disabled:opacity-50 data-disabled:data-highlighted:bg-transparent
            desktop:min-h-8 {item.danger ? 'text-danger' : 'text-ink'}"
        >
          {#if item.icon}<item.icon class="size-4 shrink-0 {item.danger ? '' : (item.iconClass ?? 'text-muted')}" />{/if}
          <span class="min-w-0 flex-1 truncate">{item.label}</span>
          {#if item.checked}<Check class="size-4 text-accent" />{/if}
          {#if item.shortcut && !hideShortcuts}<span class="text-xs text-faint phone:hidden">{item.shortcut}</span>{/if}
        </DropdownMenu.Item>
      {/each}
    </DropdownMenu.Content>
  </DropdownMenu.Portal>
</DropdownMenu.Root>
