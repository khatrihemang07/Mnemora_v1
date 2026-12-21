<!--
  DragLayer: what floats above the page while something is dragged: a label that follows the pointer
  (the Task's title, or the List's name, and below it what dropping here would change: "→ Sat",
  "→ P1", "→ 🏠 Home") and the line that shows where it would land. Both ignore the pointer.
  `kind` picks which drag this instance draws: Tasks are dragged from the page, Lists from the
  Lists menu, and each is mounted where its drag starts. Both are moved to the end of `<body>`: a
  page that is mid-slide is transformed, which would make a fixed label sit under a popover.
-->
<script lang="ts">
  import { plainTitle } from './notes';
  import { labelPosition } from './drag-math';
  import { drag } from './drag.svelte';

  /** Moves the node to the end of `<body>`, out of any transformed ancestor. */
  function toBody(node: HTMLElement) {
    document.body.append(node);
    return { destroy: () => node.remove() };
  }

  let { kind }: { kind: 'task' | 'list' } = $props();

  let labelW = $state(0);
  let labelH = $state(0);
  let viewW = $state(0);
  let viewH = $state(0);
  const at = $derived(
    labelPosition({ x: drag.x, y: drag.y }, { width: labelW, height: labelH }, { width: viewW, height: viewH }),
  );
  const item = $derived(drag.item?.kind === kind ? drag.item : null);
  const name = $derived(
    item?.kind === 'task' ? plainTitle(item.task.title) : item?.kind === 'list' ? item.list.name : '',
  );
</script>

<svelte:window bind:innerWidth={viewW} bind:innerHeight={viewH} />

{#if item}
  {#if drag.line}
    <div
      use:toBody
      aria-hidden="true"
      class="pointer-events-none fixed z-60 h-0.5 -translate-y-1/2 rounded-full bg-hue-todo"
      style="left: {drag.line.left}px; top: {drag.line.top}px; width: {drag.line.width}px"
    >
      <span class="absolute top-1/2 -left-1 size-2 -translate-y-1/2 rounded-full bg-hue-todo"></span>
    </div>
  {/if}
  <div
    use:toBody
    aria-hidden="true"
    bind:clientWidth={labelW}
    bind:clientHeight={labelH}
    class="pointer-events-none fixed top-0 left-0 z-60 max-w-[min(18rem,calc(100vw-1rem))] rounded-md bg-pop px-3 py-1.5 text-sm shadow-pop"
    style="transform: translate({at.x}px, {at.y}px)"
  >
    <div class="truncate">{name}</div>
    {#if drag.summary}
      <div class="mt-px truncate text-xs text-hue-todo">→ {drag.summary}</div>
    {/if}
  </div>
{/if}
