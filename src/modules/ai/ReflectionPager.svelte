<!--
  ReflectionPager: the row under the kind control: ‹ Tue 15 Dec › and a calendar button. The label is
  a button too; both open the picker. Forward stops at the current period and back at the earliest
  record (`canForward`, `canBack`). On a phone the row is a `data-no-pager` strip whose sideways swipe
  steps the date too (as Todo's `WeekStrip` does for weeks): the row follows the finger, a third of
  its width or a flick commits (the Module pager's maths, lib/swipe.ts), the old period slides out and
  the new one comes in from the other side; where stepping is disabled it rubber-bands and springs
  back. The click that ends a swipe is swallowed. Under reduced motion it still follows the finger and
  the settle is instant. A swipe on the page still changes Module. `ref` is the strip, where the
  picker hangs.
-->
<script lang="ts">
  import CalendarDays from '~icons/lucide/calendar-days';
  import ChevronLeft from '~icons/lucide/chevron-left';
  import ChevronRight from '~icons/lucide/chevron-right';
  import { cssTimeMs } from '../../lib/css-time';
  import { createPagerGesture, type PagerGesture } from '../../lib/swipe';
  import Button from '../../lib/ui/Button.svelte';
  import IconButton from '../../lib/ui/IconButton.svelte';
  import { prefersReducedMotion } from '../../lib/ui/reduced-motion';
  import { viewport } from '../../lib/viewport.svelte';

  interface Props {
    label: string;
    /** "Day", "Week" or "Month": names the arrows. */
    noun: string;
    canBack: boolean;
    canForward: boolean;
    pickerOpen: boolean;
    onstep: (direction: -1 | 1) => void;
    onpicker: () => void;
    ref?: HTMLElement | null;
  }
  let { label, noun, canBack, canForward, pickerOpen, onstep, onpicker, ref = $bindable(null) }: Props =
    $props();

  /** A release settles over this many `--dur`, as the Module pager does. */
  const SETTLE_DURS = 2;
  /** A click this soon after a swipe is its tail and must not press a button. */
  const CLICK_GUARD_MS = 350;

  /** The row that moves with the finger. */
  let track = $state<HTMLDivElement | null>(null);
  let gesture: PagerGesture | null = null;
  let pointer = -1;
  let locked = false;
  let clickGuardUntil = 0;
  let x = 0;
  /** Where the strip's left edge was when the finger went down: the gesture's x is strip-relative. */
  let originX = 0;
  /** A settle is running: a new touch waits for it. */
  let settling = false;

  const css = (name: string) => getComputedStyle(document.documentElement).getPropertyValue(name);

  function place(to: number) {
    if (track) track.style.transform = to === 0 ? '' : `translate3d(${to}px,0,0)`;
  }

  /** Slides the row between two offsets, then leaves it at the second. Instant under reduced motion. */
  async function slide(from: number, to: number) {
    const ms = prefersReducedMotion() ? 0 : cssTimeMs(css('--dur')) * SETTLE_DURS;
    if (!track || ms <= 0 || from === to) return place(to);
    const a = track.animate(
      [{ transform: `translate3d(${from}px,0,0)` }, { transform: `translate3d(${to}px,0,0)` }],
      { duration: ms, easing: css('--ease').trim() || 'ease-out', fill: 'forwards' },
    );
    try {
      await a.finished;
    } catch {
      // cancelled: fall through to the end state
    }
    place(to);
    a.cancel();
  }

  function onpointerdown(e: PointerEvent) {
    if (e.pointerType !== 'touch' || !viewport.isPhone || !ref || !e.isPrimary || settling) return;
    originX = ref.getBoundingClientRect().left;
    // Dragged right shows the earlier period (back), left the later one (forward).
    gesture = createPagerGesture({ width: ref.clientWidth, hasPrev: canBack, hasNext: canForward });
    pointer = e.pointerId;
    locked = false;
    gesture.down(e.clientX - originX, e.clientY, e.timeStamp);
  }

  function onpointermove(e: PointerEvent) {
    if (!gesture || e.pointerId !== pointer) return;
    const r = gesture.move(e.clientX - originX, e.clientY, e.timeStamp);
    if (r.phase === 'vertical') return abort();
    if (r.phase !== 'locked') return;
    locked = true;
    x = r.offset;
    place(x);
  }

  async function onpointerup(e: PointerEvent) {
    if (!gesture || e.pointerId !== pointer || !ref) return;
    const step = gesture.up(e.clientX - originX, e.clientY, e.timeStamp);
    const wasLocked = locked;
    abort();
    if (!wasLocked) return;
    clickGuardUntil = performance.now() + CLICK_GUARD_MS;
    const width = ref.clientWidth;
    settling = true;
    try {
      if (step === 0) return await slide(x, 0);
      // Out the way the finger went, then the next period comes in from the other side.
      await slide(x, -step * width);
      onstep(step);
      await slide(step * width, 0);
    } finally {
      settling = false;
    }
  }

  /** The system took the touch: a locked drag settles back where it was. */
  async function onpointercancel(e: PointerEvent) {
    if (e.pointerId !== pointer) return;
    const wasLocked = locked;
    abort();
    if (!wasLocked) return;
    clickGuardUntil = performance.now() + CLICK_GUARD_MS;
    settling = true;
    try {
      await slide(x, 0);
    } finally {
      settling = false;
    }
  }

  function abort() {
    gesture?.cancel();
    gesture = null;
    pointer = -1;
    locked = false;
  }

  function onclickcapture(e: MouseEvent) {
    if (performance.now() >= clickGuardUntil) return;
    e.preventDefault();
    e.stopPropagation();
  }
</script>

<div
  bind:this={ref}
  data-no-pager
  role="presentation"
  class="touch-pan-y overflow-x-clip phone:w-full"
  {onpointerdown}
  {onpointermove}
  {onpointerup}
  {onpointercancel}
  {onclickcapture}
>
<!-- A fixed grid: a spacer as wide as the calendar button keeps ‹ label › centred, and the label's column never changes width, so the arrows stay put whatever the kind. -->
<div
    bind:this={track}
    class="mx-auto grid w-fit max-w-full grid-cols-[2.25rem_2.25rem_minmax(0,11rem)_2.25rem_2.25rem] items-center gap-1 phone:grid-cols-[2.75rem_2.75rem_minmax(0,11rem)_2.75rem_2.75rem]"
  >
    <span aria-hidden="true"></span>
    <IconButton
      icon={ChevronLeft}
      label="Previous {noun}"
      shortcut="←"
      class="phone:size-11"
      disabled={!canBack}
      onclick={() => onstep(-1)}
    />
    <Button
      variant="ghost"
      class="w-full min-w-0 font-content! text-base! font-medium! phone:h-11!"
      aria-label="Choose a date, now {label}"
      aria-haspopup="dialog"
      aria-expanded={pickerOpen}
      aria-live="polite"
      onclick={onpicker}><span class="truncate">{label}</span></Button
    >
    <IconButton
      icon={ChevronRight}
      label="Next {noun}"
      shortcut="→"
      class="phone:size-11"
      disabled={!canForward}
      onclick={() => onstep(1)}
    />
    <IconButton
      icon={CalendarDays}
      label="Choose a date"
      shortcut="/"
      class="phone:size-11"
      aria-expanded={pickerOpen}
      onclick={onpicker}
    />
  </div>
</div>
