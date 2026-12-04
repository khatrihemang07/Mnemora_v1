<!--
  ActivityRow: one row of Activity, two lines: the item's current title in bold, then what changed
  (as it was then) in muted text, the time at the right and the tags under it, muted, only the ones
  that are not the default. A deleted item's title is struck through and tagged "deleted"; a Conflict
  row is tinted with a Resolve link. Click or Enter selects it (the page opens that item's History).
  `nested` is a row inside an expanded burst; `selected` shades the one row whose History is open (the stronger Active shade, so a hovered row never reads as a second selection).
-->
<script lang="ts">
  import type { ActivityRowView, ActivitySource } from '../ipc/bindings';
  import ListRow from '../ui/ListRow.svelte';
  import type { TimeFormat } from '../time/format';
  import { kindIcon } from './kind-icons';
  import { DOT, hueOf, isConflict, type Tag, tagsOf, timeText } from './rows';

  interface Props {
    row: ActivityRowView;
    /** What Rust calls each source, for the tag line. */
    sources: ActivitySource[] | undefined;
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
    sources,
    timeFormat,
    oneModule = false,
    nested = false,
    divided,
    selected = false,
    onselect,
    onresolve,
  }: Props = $props();

  const Icon = $derived(kindIcon(row.item.module, row.kind));
  const tags = $derived(tagsOf(row, { oneModule, sources }));
  const conflict = $derived(isConflict(row));
  const deleted = $derived(row.status === 'deleted');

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
  role={onselect ? 'button' : undefined}
  tabindex={onselect ? 0 : undefined}
  data-activity-row={row.key}
  data-kind={row.kind}
  data-module={row.item.module}
  aria-pressed={onselect ? selected : undefined}
  {divided}
  interactive={!!onselect && !selected}
  class="flex items-start gap-3 {onselect ? 'cursor-pointer' : ''} {selected ? 'bg-active' : ''}
    {conflict ? 'bg-[color-mix(in_oklch,var(--warning)_14%,transparent)]' : ''}"
  style="--h: var({hueOf(row.item.module)})"
  onclick={() => onselect?.(row)}
  {onkeydown}
>
  <span
    class="mt-px grid size-8 shrink-0 place-items-center rounded-sm bg-[color-mix(in_oklch,var(--h)_16%,transparent)] text-(--h)"
  >
    <Icon class="size-4" />
  </span>
  <div class="min-w-0 flex-1">
    <div class="flex items-baseline gap-2">
      <span
        class="min-w-0 flex-1 truncate font-content font-(weight:--display-weight) text-ink {deleted ? 'line-through decoration-faint' : ''}"
      >
        {row.title}
      </span>
      <span class="shrink-0 text-xs text-faint tabular-nums">{timeText(row.at, timeFormat)}</span>
    </div>
    <div class="font-content text-sm text-muted wrap-anywhere" data-activity-change>
      <span class="font-medium">{row.label}</span>{#if row.detail}<span class="text-faint">{DOT}</span>{row.detail}{/if}
      {#if row.excerpt}<span class="text-faint">{DOT}</span><span class="italic">‘{row.excerpt}’</span>{/if}
    </div>
    {#if tags.length > 0 || conflict}
      <div class="mt-0.5 flex flex-wrap items-center gap-x-1.5 text-xs text-faint" data-activity-tags>
        {#each tags as tag, i (i)}
          {@render tagText(tag, i)}
        {/each}
        {#if conflict}
          {#if tags.length > 0}<span aria-hidden="true">·</span>{/if}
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

<!-- A nested row (inside an opened burst) is indented as a whole, hairline included. -->
{#if nested}<div class="ml-6">{@render line()}</div>{:else}{@render line()}{/if}

{#snippet tagText(tag: Tag, i: number)}
  {#if i > 0}<span aria-hidden="true">·</span>{/if}
  <span class={tag.kind === 'deleted' ? 'line-through' : ''}>{tag.text}</span>
{/snippet}
