<!--
  TaskModal: the desktop Task modal's shell, drawn inside TaskSheet's fixed-size Sheet (min(860px, 92vw)
  by min(760px, 88vh); it never resizes with its content or when stepping to another Task). A header
  bar with a faint hairline under it: at the left the List breadcrumb (the List's glyph and name; it opens
  that List), once the title has scrolled out of the main column "◇ Title" with a muted "in List"
  under it; at the right ↑ ↓ (previous and next Task, off at the ends), ⋯ and ×. Under it two columns:
  the main column (`children`, scrolls on its own, with a `dock` strip under it for the pinned comment composer, or the History list with a "← Back" bar while
  `showHistory`) and the side panel (`panel`, the same surface, 220 to 260px, fixed while the main
  column scrolls; `dimmed` to 40% and inert while the Task is edited). From 720px to 900px windows the panel keeps its 220px and the main column shrinks.
  The phone has its own layout in TaskSheetBody.
-->
<script lang="ts">
  import type { Snippet } from 'svelte';
  import ArrowDown from '~icons/lucide/arrow-down';
  import ArrowLeft from '~icons/lucide/arrow-left';
  import ArrowUp from '~icons/lucide/arrow-up';
  import Ellipsis from '~icons/lucide/ellipsis';
  import Inbox from '~icons/lucide/inbox';
  import X from '~icons/lucide/x';
  import IconButton from '../../lib/ui/IconButton.svelte';
  import ListGlyph from './ListGlyph.svelte';

  interface Props {
    /** The Task's List, or null for the Inbox. */
    list: { name: string; emoji: string | null } | null;
    /** The title as plain text, for the sticky header. */
    title: string;
    /** The title has scrolled out of the main column: the header names the Task. */
    stuck: boolean;
    canPrev: boolean;
    canNext: boolean;
    onprev: () => void;
    onnext: () => void;
    onlist: () => void;
    onclose: () => void;
    onmore: () => void;
    /** Bind to anchor the ⋯ menu to its button. */
    moreRef?: HTMLButtonElement | null;
    /** The Task is being edited: the side panel steps back. */
    dimmed: boolean;
    /** The main column shows the History list (View history) with a Back bar. */
    showHistory: boolean;
    onback: () => void;
    /** Bind to get the strip under the main column's scroller, where Comments pin their composer. */
    dock?: HTMLElement | null;
    /** The Task's checkbox, small, for the sticky header. */
    mark: Snippet;
    /** The main column's content. */
    children: Snippet;
    /** The History list. */
    history: Snippet;
    /** The side panel's rows. */
    panel: Snippet;
  }
  let {
    list,
    title,
    stuck,
    canPrev,
    canNext,
    onprev,
    onnext,
    onlist,
    onclose,
    onmore,
    moreRef = $bindable(null),
    dock = $bindable(null),
    dimmed,
    showHistory,
    onback,
    mark,
    children,
    history,
    panel,
  }: Props = $props();

  const name = $derived(list?.name ?? 'Inbox');
</script>

<div data-task-sheet class="flex h-full min-h-0 flex-col bg-pop">
  <header class="flex h-12 flex-none items-center gap-1 border-b border-hairline pr-2.5 pl-3">
    <div class="flex min-w-0 flex-1 items-center">
      {#if stuck && !showHistory}
        <div class="flex min-w-0 items-center gap-2.5 pl-1">
          {@render mark()}
          <div class="flex min-w-0 flex-col leading-tight">
            <span class="truncate font-content text-sm font-(weight:--display-weight) text-ink">{title}</span>
            <span class="truncate text-xs text-muted">in {name}</span>
          </div>
        </div>
      {:else}
        <button
          type="button"
          aria-label="List: {name}. Open this list"
          onclick={onlist}
          class="flex min-h-8 min-w-0 cursor-pointer items-center gap-2 rounded-sm px-2 text-sm text-muted transition-colors duration-(--dur) ease-out hover:bg-hover hover:text-ink"
        >
          {#if list}<ListGlyph emoji={list.emoji} class="[&_span]:text-sm [&_svg]:size-3.5" />{:else}<Inbox class="size-3.5 shrink-0" />{/if}
          <span class="truncate font-content">{name}</span>
        </button>
      {/if}
    </div>
    <IconButton icon={ArrowUp} label="Previous Task" shortcut="⌘↑" disabled={!canPrev} onclick={onprev} />
    <IconButton icon={ArrowDown} label="Next Task" shortcut="⌘↓" disabled={!canNext} onclick={onnext} />
    <IconButton bind:ref={moreRef} icon={Ellipsis} label="Task actions" onclick={onmore} />
    <IconButton icon={X} label="Close" onclick={onclose} />
  </header>

  <div class="flex min-h-0 flex-1">
    <div class="flex min-w-0 flex-1 flex-col">
    <div data-sheet-scroll class="min-h-0 flex-1 overflow-y-auto overscroll-contain px-6 pt-4 pb-6 [scrollbar-gutter:stable]">
      <!-- The Task stays mounted under the History list, so a title being edited keeps its text. -->
      <div class:hidden={showHistory}>{@render children()}</div>
      {#if showHistory}
        <div class="flex flex-col gap-3">
          <button
            type="button"
            onclick={onback}
            class="-ml-1.5 flex min-h-8 w-fit cursor-pointer items-center gap-1.5 rounded-sm px-1.5 text-sm font-medium text-muted transition-colors duration-(--dur) ease-out hover:bg-hover hover:text-ink"
          >
            <ArrowLeft class="size-4" />Back
          </button>
          {@render history()}
        </div>
      {/if}
    </div>
    <!-- Under the scroller, not in it: a pinned composer never covers the last Comment. It keeps the
         same gutter as the scroller, so the composer lines up with the Comments above it. -->
    <div bind:this={dock} class="relative flex-none overflow-y-hidden empty:hidden [scrollbar-gutter:stable]" class:hidden={showHistory}></div>
    </div>
    <aside
      aria-label="Task fields"
      inert={dimmed}
      class="w-[clamp(220px,30%,260px)] flex-none overflow-y-auto px-4 py-4 transition-opacity duration-(--dur) ease-out {dimmed ? 'opacity-40' : ''}"
    >
      {@render panel()}
    </aside>
  </div>
</div>
