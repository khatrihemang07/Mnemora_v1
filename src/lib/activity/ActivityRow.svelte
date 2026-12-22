<!--
  ActivityRow: one row of Activity, laid out like a Journal Entry's: on a desktop the time in a 4rem
  left column, then a small icon in the Module's hue before the item's current title, what changed
  (as it was then) in muted text under it, and the tags under that, muted, only the ones that are
  not the default. On a phone the time sits above the text, small, as the Journal's Entry does. A deleted item's title is struck through and tagged "deleted"; a Conflict
  row is tinted with a Resolve link. Click or Enter selects it (the page opens that item's History); ⌥↵ or ⇧F10 opens its menu. It is one Tab stop, and ↑ ↓ walk between rows (the page does that).
  `nested` is a row inside an expanded burst; `selected` shades the one row whose History is open (the stronger Active shade, so a hovered row never reads as a second selection).
-->
<script lang="ts">
  import Undo2 from '~icons/lucide/undo-2';
  import type { ActivityRowView } from '../ipc/bindings';
  import { LongPress } from '../long-press';
  import { claimGesture } from '../pager-guard';
  import { rowStops } from '../row-stops';
  import ListRow from '../ui/ListRow.svelte';
  import Menu, { type MenuAnchor, type MenuItem } from '../ui/Menu.svelte';
  import type { TimeFormat } from '../time/format';
  import { kindIcon } from './kind-icons';
  import RowMarks from './RowMarks.svelte';
  import { changeText, sourceMark, undoSubject } from './undo';
  import UndoControls from './UndoControls.svelte';
  import { undoChange } from './undo-actions.svelte';
  import { DOT, hueOf, isConflict, type Tag, tagsOf, timeText } from './rows';

  interface Props {
    row: ActivityRowView;
    timeFormat: TimeFormat;
    /** The page is filtered to one Module, so its tag is left out. */
    oneModule?: boolean;
    nested?: boolean;
    /** A hairline above the row (a virtual list wraps rows, so ListRow cannot see its sibling). */
    divided?: boolean;
    selected?: boolean;
    onselect?: (row: ActivityRowView) => void;
    /** A Conflict row's Resolve link. */
    onresolve?: (row: ActivityRowView) => void;
  }
  let {
    row,
    timeFormat,
    oneModule = false,
    nested = false,
    divided,
    selected = false,
    onselect,
    onresolve,
  }: Props = $props();

  const Icon = $derived(kindIcon(row.item.module, row.kind));
  const tags = $derived(tagsOf(row, { oneModule }));
  const conflict = $derived(isConflict(row));
  const deleted = $derived(row.status === 'deleted');
  const marked = $derived(sourceMark(row, timeFormat) !== null);

  let rowEl = $state<HTMLElement | null>(null);
  let menuOpen = $state(false);
  let menuAnchor = $state.raw<MenuAnchor | null>(null);
  const actions = $derived.by((): MenuItem[] =>
    row.undoable && !row.undone
      ? [
          {
            label: `Undo ${changeText(row)}`,
            icon: Undo2,
            onselect: () => void undoChange(row.record, undoSubject(row)),
          },
        ]
      : [],
  );

  function openMenu(anchor: MenuAnchor) {
    if (actions.length === 0 || menuOpen) return;
    menuAnchor = anchor;
    menuOpen = true;
  }

  /** Right-click on a desktop, and the long-press Android turns into a context menu. */
  function oncontextmenu(e: MouseEvent) {
    if (actions.length === 0) return;
    e.preventDefault();
    openMenu(e.clientX === 0 && e.clientY === 0 && rowEl ? rowEl : { x: e.clientX, y: e.clientY });
  }

  // Where the platform has no context menu for touch, a long-press stands in for it.
  const press = new LongPress({
    onpress: (x, y) => {
      claimGesture(rowEl);
      openMenu({ x, y });
    },
  });
  const touchLike = (e: PointerEvent) => e.pointerType === 'touch' || e.pointerType === 'pen';

  /** The lift after a long-press must not also select the row. */
  function onrowclick() {
    if (press.fired) {
      press.fired = false;
      return;
    }
    onselect?.(row);
  }

  function onkeydown(e: KeyboardEvent) {
    if (e.target !== e.currentTarget) return;
    if (e.key === 'Enter' || e.key === ' ') {
      e.preventDefault();
      onselect?.(row);
    }
  }
</script>

<!-- A row is a button for the keyboard and a screen reader; its Resolve link is a real button inside, so the row is a div with a role (and a tab stop only when it can be selected). -->
{#snippet line()}
<ListRow
  bind:ref={rowEl}
  role={onselect ? 'button' : undefined}
  tabindex={onselect ? 0 : undefined}
  data-activity-row={row.key}
  {@attach onselect ? rowStops({ group: 'activity', onmenu: () => rowEl && openMenu(rowEl) }) : undefined}
  data-kind={row.kind}
  data-module={row.item.module}
  aria-pressed={onselect ? selected : undefined}
  {divided}
  interactive={!!onselect && !selected}
  class="group grid gap-0.5 desktop:grid-cols-[4rem_1fr] desktop:gap-x-3.5 {onselect ? 'cursor-pointer' : ''} {selected ? 'bg-active' : ''}
    {conflict ? 'bg-[color-mix(in_oklch,var(--warning)_14%,transparent)]' : ''}"
  style="--h: var({hueOf(row.item.module)})"
  onclick={onrowclick}
  {onkeydown}
  {oncontextmenu}
  onpointerdown={(e: PointerEvent) => touchLike(e) && actions.length > 0 && press.start(e.clientX, e.clientY)}
  onpointermove={(e: PointerEvent) => touchLike(e) && press.move(e.clientX, e.clientY)}
  onpointerup={() => press.cancel()}
  onpointercancel={() => press.cancel()}
>
  <time class="text-xs text-faint tabular-nums desktop:pt-[3px]">
    {timeText(row.at, timeFormat)}
  </time>
  <div class="min-w-0">
    <div class="flex items-center gap-1.5">
      <Icon class="size-3.5 shrink-0 text-(--h)" />
      <span
        class="min-w-0 flex-1 truncate font-content font-(weight:--display-weight) text-ink {deleted ? 'line-through decoration-faint' : ''}"
      >
        {row.title}
      </span>
      <UndoControls {row} />
    </div>
    <div class="font-content text-sm text-muted wrap-anywhere" data-activity-change>
      <span class="font-medium">{row.label}</span>{#if row.detail}<span class="text-faint">{DOT}</span>{row.detail}{/if}
      {#if row.excerpt}<span class="text-faint">{DOT}</span><span class="italic">‘{row.excerpt}’</span>{/if}
    </div>
    {#if tags.length > 0 || conflict || marked || row.undone}
      <div class="mt-0.5 flex flex-wrap items-center gap-x-1.5 text-xs text-faint" data-activity-tags>
        {#each tags as tag, i (i)}
          {@render tagText(tag, i)}
        {/each}
        {#if marked}
          {#if tags.length > 0}<span aria-hidden="true">·</span>{/if}
          <RowMarks {row} {timeFormat} />
        {/if}
        {#if row.undone}
          {#if tags.length > 0 || marked}<span aria-hidden="true">·</span>{/if}
          <span data-undone>Undone</span>
        {/if}
        {#if conflict}
          {#if tags.length > 0 || marked || row.undone}<span aria-hidden="true">·</span>{/if}
          <button
            type="button"
            class="cursor-pointer rounded-sm font-semibold text-warning-ink hover:underline"
            onclick={(e) => {
              e.stopPropagation();
              onresolve?.(row);
            }}
            onkeydown={(e) => e.stopPropagation()}
          >
            Resolve
          </button>
        {/if}
      </div>
    {/if}
  </div>
</ListRow>
{/snippet}

<Menu bind:open={menuOpen} anchor={menuAnchor} items={actions} label="Row actions" returnFocus={rowEl} />

<!-- A nested row (inside an opened burst) is indented as a whole, hairline included. -->
{#if nested}<div class="ml-6">{@render line()}</div>{:else}{@render line()}{/if}

{#snippet tagText(tag: Tag, i: number)}
  {#if i > 0}<span aria-hidden="true">·</span>{/if}
  <span class={tag.kind === 'deleted' ? 'line-through' : ''}>{tag.text}</span>
{/snippet}
