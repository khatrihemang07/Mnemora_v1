<!--
  NextRow: one item of Next, as Home's Next card and the Reflection view show it. The line is a
  button that opens its Entry or Task (plain text when it is about neither). Where it can be
  dismissed, a desktop shows × on hover and focus; a phone swipes the row sideways (a screen reader
  on a phone still reaches the button). The row opts out of the Module pager so its swipe is its own.
-->
<script lang="ts">
  import X from '~icons/lucide/x';
  import type { NextItem } from '../../lib/ipc/bindings';
  import { lockAxis } from '../../lib/swipe';
  import IconButton from '../../lib/ui/IconButton.svelte';
  import ListRow from '../../lib/ui/ListRow.svelte';
  import { viewport } from '../../lib/viewport.svelte';
  import { dismissOnRelease, swipeOffset } from './swipe-dismiss';

  interface Props {
    item: NextItem;
    /** Opens what the item is about; none when it is about nothing in particular. */
    onopen?: () => void;
    /** Dismisses the item; none where Next cannot be dismissed (a past Reflection). */
    ondismiss?: () => void;
  }

  let { item, onopen, ondismiss }: Props = $props();

  let row = $state<HTMLElement | null>(null);
  /** The row's sideways offset while a finger drags it, and the finger's start. */
  let offset = $state(0);
  let dragging = $state(false);
  let start: { x: number; y: number } | null = null;
  let axis: 'x' | 'y' | null = null;
  /** A swipe was made: the click that follows the lift is not a tap. */
  let swiped = false;

  const touchLike = (e: PointerEvent) => e.pointerType === 'touch' || e.pointerType === 'pen';

  function down(e: PointerEvent) {
    if (!ondismiss || !touchLike(e)) return;
    start = { x: e.clientX, y: e.clientY };
    axis = null;
    swiped = false;
  }

  function move(e: PointerEvent) {
    if (!start || !touchLike(e)) return;
    const dx = e.clientX - start.x;
    axis ??= lockAxis(dx, e.clientY - start.y);
    if (axis !== 'x') return;
    dragging = true;
    swiped = true;
    offset = swipeOffset(dx, row?.offsetWidth ?? 300);
  }

  function up() {
    if (start && axis === 'x' && dismissOnRelease(offset)) ondismiss?.();
    cancel();
  }

  function cancel() {
    start = null;
    axis = null;
    dragging = false;
    offset = 0;
  }
</script>

<ListRow padded={false} interactive={false} class="group">
  <div
    bind:this={row}
    role="presentation"
    data-no-pager={ondismiss ? '' : undefined}
    class="flex items-start gap-1 rounded-md px-2.5 py-2 phone:py-2.5 {ondismiss ? 'phone:touch-pan-y' : ''}
      {dragging ? '' : 'transition-transform duration-(--dur) ease-out'}"
    style:transform={offset === 0 ? undefined : `translateX(${offset}px)`}
    style:opacity={offset === 0 ? undefined : String(1 - Math.abs(offset) / 400)}
    onpointerdown={down}
    onpointermove={move}
    onpointerup={up}
    onpointercancel={cancel}
    onclickcapture={(e) => {
      if (!swiped) return;
      swiped = false;
      e.stopPropagation();
      e.preventDefault();
    }}
  >
    {#if onopen}
      <button
        type="button"
        data-user-text
        class="min-w-0 flex-1 cursor-pointer rounded-sm text-left font-content leading-[1.45] text-ink [overflow-wrap:anywhere] hover:underline hover:decoration-line-strong hover:underline-offset-2"
        onclick={onopen}
      >
        {item.line}
      </button>
    {:else}
      <p data-user-text class="min-w-0 flex-1 font-content leading-[1.45] text-ink [overflow-wrap:anywhere]">
        {item.line}
      </p>
    {/if}
    {#if ondismiss}
      <span
        class="shrink-0 transition-opacity duration-(--dur) ease-out {viewport.isPhone
          ? 'sr-only'
          : 'opacity-0 group-focus-within:opacity-100 desktop:group-hover:opacity-100'}"
      >
        <IconButton icon={X} label="Dismiss: {item.line}" size="sm" variant="quiet" onclick={ondismiss} />
      </span>
    {/if}
  </div>
</ListRow>
