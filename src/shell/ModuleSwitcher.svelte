<!--
  ModuleSwitcher (Mac and web): the panel ⌥ + scroll or swipe opens, ⌘Tab style. It appears on the
  first ⌥ + wheel event (⌥ alone shows nothing, so the ⌥ + letter Module keys stay quiet), centred
  over the window on a blurred translucent panel: one tile per Module, its sidebar icon and name, in
  the sidebar's order, always on one row (the tiles shrink, and the names get smaller in a narrow window). Each stroke of `STROKE_COMMIT_PX`, vertical or sideways (down or left is next), moves the
  highlight one Module and it stops at both ends; a notched mouse wheel moves one Module per notch.
  Letting go of ⌥ opens the highlighted Module (`onopen`, which takes its last place as a sidebar
  tap does); Esc cancels; the window losing focus commits. With a dialog or menu open, or focus in a
  text field, ⌥ + scroll just scrolls. Where the strokes begin and end is `lib/stroke.ts`. Under
  Reduce motion the highlight jumps and the panel appears without scaling.
-->
<script lang="ts">
  import { onMount } from 'svelte';
  import type { NavEntry } from '../lib/router';
  import { modalOpen, startsOnEditable } from '../lib/pager-guard';
  import { onScrollPhase } from '../lib/scroll-phases';
  import { slideMs } from '../lib/slide-track';
  import { prefersReducedMotion } from '../lib/ui/reduced-motion';
  import {
    endModel,
    initialModel,
    modelKeyup,
    modelPhase,
    modelWheel,
    type Switcher,
    type SwitcherEnd,
    type SwitcherModel,
  } from './module-switcher';

  let {
    entries,
    currentId,
    onopen,
  }: {
    /** The Modules in the sidebar's order (`sidebarWalk`). */
    entries: readonly NavEntry[];
    /** The Module that is open now: where the highlight starts. */
    currentId: string | undefined;
    onopen: (entry: NavEntry) => void;
  } = $props();

  // The model is fed every wheel event and phase, open or not (`module-switcher.ts`).
  let model = initialModel();
  let sw = $state.raw<Switcher | null>(null);

  function apply(next: SwitcherModel, to: number | null) {
    model = next;
    sw = next.open;
    const entry = to === null ? undefined : entries[to];
    if (entry) onopen(entry);
  }

  function end(how: SwitcherEnd) {
    const r = endModel(model, how);
    apply(r.model, r.to);
  }

  function onwheel(e: WheelEvent) {
    if (e.ctrlKey) return;
    const r = modelWheel(model, {
      t: e.timeStamp,
      deltaX: e.deltaX,
      deltaY: e.deltaY,
      deltaMode: e.deltaMode,
      natural: (e as WheelEvent & { webkitDirectionInvertedFromDevice?: boolean })
        .webkitDirectionInvertedFromDevice,
      alt: e.altKey,
      at: entries.findIndex((x) => x.id === currentId),
      size: entries.length,
      allowed: !modalOpen() && !startsOnEditable(e.target) && !startsOnEditable(document.activeElement),
    });
    apply(r.model, r.to);
    if (r.claim) e.preventDefault();
  }

  function onkeyup(e: KeyboardEvent) {
    if (e.key !== 'Alt') return;
    const r = modelKeyup(model);
    apply(r.model, r.to);
  }

  const onblur = () => end('blur');

  function onkeydown(e: KeyboardEvent) {
    if (e.key !== 'Escape' || !sw) return;
    e.preventDefault();
    e.stopImmediatePropagation();
    end('cancel');
  }

  // Capture, before anything under the pointer scrolls; the wheel must be cancelable to be ours.
  onMount(() => {
    window.addEventListener('wheel', onwheel, { capture: true, passive: false });
    window.addEventListener('keydown', onkeydown, { capture: true });
    window.addEventListener('keyup', onkeyup);
    window.addEventListener('blur', onblur);
    const off = onScrollPhase((m) => {
      model = modelPhase(model, m);
    });
    return () => {
      window.removeEventListener('wheel', onwheel, { capture: true });
      window.removeEventListener('keydown', onkeydown, { capture: true });
      window.removeEventListener('keyup', onkeyup);
      window.removeEventListener('blur', onblur);
      off();
    };
  });

  /** The panel fades in, and scales up a little unless Reduce motion is on. */
  function pop(_node: Element) {
    const flat = prefersReducedMotion();
    return {
      duration: slideMs(1),
      css: (t: number) => `opacity: ${t}; ${flat ? '' : `transform: scale(${0.96 + 0.04 * t})`}`,
    };
  }
</script>

{#if sw}
  <div class="pointer-events-none fixed inset-0 z-[80] grid place-items-center">
    <div
      transition:pop
      role="listbox"
      aria-label="Switch Module"
      class="flex max-w-[92vw] flex-nowrap justify-center gap-1 rounded-lg border border-line bg-pop/80 p-2 shadow-pop backdrop-blur-md"
    >
      {#each entries as entry, i (entry.id)}
        {@const Icon = entry.icon}
        {@const on = sw.at === i}
        <div
          role="option"
          aria-selected={on}
          class="flex w-28 min-w-0 flex-col items-center gap-1.5 rounded-md px-1 py-3 transition-colors duration-(--dur) ease-out {on ? 'bg-active font-semibold text-ink' : 'text-muted'}"
        >
          <span style:color={on ? `var(${entry.accentVar})` : undefined} class="grid place-items-center">
            <Icon class="size-6" />
          </span>
          <span class="max-w-full truncate font-content text-xs min-[1100px]:text-sm">{entry.name}</span>
        </div>
      {/each}
    </div>
  </div>
{/if}
