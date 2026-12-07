<!--
  PagePager (phone): the page area and the tab bar as one pager. A sideways drag anywhere moves one
  Module along the walk (the tabs, then More, Settings last): the current page follows the finger and
  the neighbour's real page is mounted beside it once the drag locks sideways. Past a third of the
  width, or on a flick, the neighbour becomes the current page (the same instance, no remount);
  otherwise it springs back. It stops at both ends with a rubber band. A vertical start stays a
  native scroll (`touch-action: pan-y`, see app.css). The drag never starts near the screen edges
  (Android's Back gesture), with a text field focused, over a sheet or menu, or over content that
  scrolls sideways (`data-no-pager` opts a region out). The moving track has no transform while idle,
  so `position: fixed` children keep working. Drag logic lives in lib/swipe.ts (`createPagerGesture`).
-->
<script lang="ts">
  import { createQuery } from '@tanstack/svelte-query';
  import { flushSync, type Snippet, untrack } from 'svelte';
  import { lightTick } from '../lib/haptic';
  import { navEntries, type NavEntry, PageView, type PageScrollStore } from '../lib/router';
  import type { RoutePath } from '../lib/router';
  import { loadPage } from '../lib/router/page-cache';
  import { splitPath } from '../lib/router/path';
  import { GESTURE_CLAIMED, pagerBlocked } from '../lib/pager-guard';
  import { readCore } from '../lib/settings/core';
  import { settingsQuery } from '../lib/settings/queries';
  import { createPagerGesture, type PagerGesture } from '../lib/swipe';
  import { viewport } from '../lib/viewport.svelte';
  import { useEnabledModules } from './enabled.svelte';
  import { moduleMemory } from './module-memory.svelte';
  import { activeModuleId, moduleWalk, visibleTabs } from './phone-tabs';
  import { router } from './router';

  interface Props {
    scroll: PageScrollStore;
    /** The tab bar, drawn under the pages and part of the drag surface. */
    bar: Snippet;
  }
  let { scroll, bar }: Props = $props();

  /** A click this soon after a sideways drag is its tail and must not activate anything. */
  const CLICK_GUARD_MS = 350;
  /** The settle takes this many `--dur` (zero under Reduce motion). */
  const SETTLE_DURS = 2;

  const settings = createQuery(() => settingsQuery);
  const enabled = useEnabledModules();
  const entries = $derived(navEntries(enabled.list));
  const ids = $derived(entries.map((e) => e.id));
  // The same tabs the bar shows (unknown Modules dropped, at most four), so the walk matches it.
  const tabIds = $derived(visibleTabs(readCore(settings.data?.values).phoneTabs, ids));
  const walk = $derived(moduleWalk(tabIds, ids));
  const currentId = $derived(activeModuleId(router.pathname, entries));
  const at = $derived(currentId === undefined ? -1 : walk.indexOf(currentId));
  const entryOf = (id: string | undefined): NavEntry | undefined => entries.find((e) => e.id === id);
  const neighbour = (step: -1 | 1): NavEntry | undefined => entryOf(at === -1 ? undefined : walk[at + step]);
  const prev = $derived(neighbour(-1));
  const next = $derived(neighbour(1));

  /** The pages in the track, each fixed to a side (-1 left, 0 centre, 1 right). Null while idle: just the current page. */
  let shown = $state<{ id: string; side: -1 | 0 | 1 }[] | null>(null);
  const slots = $derived(shown ?? [{ id: currentId ?? '', side: 0 as const }]);
  /** The idle centre page is always live, even when no Module owns the path (it then draws the router's address). */
  const isLive = (id: string) => id === currentId || (currentId === undefined && id === '');

  /** Where a neighbour's page stands while it is previewed: its Module's last place. */
  function previewAddress(id: string) {
    const entry = entryOf(id);
    return splitPath(entry ? moduleMemory.resume(entry) : '/');
  }

  // The neighbours' JS arrives while the browser is idle, so a drag finds their pages ready.
  $effect(() => {
    const paths = [prev, next].flatMap((e) => (e ? [moduleMemory.resume(e)] : []));
    const idle = window.requestIdleCallback ?? ((f: () => void) => window.setTimeout(f, 200));
    const cancel = window.cancelIdleCallback ?? window.clearTimeout;
    const handle = idle(() => {
      for (const p of paths) void loadPage(splitPath(p).pathname);
    });
    return () => cancel(handle);
  });

  let wrapper: HTMLElement;
  let track: HTMLElement;
  let gesture: PagerGesture | null = null;
  let pointer = -1;
  const down = new Set<number>();
  let locked = false;
  let settling = false;
  let offset = 0;
  let raf = 0;
  let clickGuardUntil = 0;

  /** The easing token, read like `--dur` so Reduce motion and theme changes reach the settle. */
  const settleEasing = () =>
    getComputedStyle(document.documentElement).getPropertyValue('--ease').trim() || 'ease-out';

  const settleMs = () =>
    (Number.parseFloat(getComputedStyle(document.documentElement).getPropertyValue('--dur')) || 0) *
    SETTLE_DURS;

  function paint(x: number) {
    offset = x;
    if (raf) return;
    raf = requestAnimationFrame(() => {
      raf = 0;
      track.style.transform = `translate3d(${offset}px,0,0)`;
    });
  }

  /** Slides the track to `x` (the settle), then leaves it there. */
  async function slideTo(x: number) {
    cancelAnimationFrame(raf);
    raf = 0;
    const ms = settleMs();
    if (ms > 0 && x !== offset) {
      const a = track.animate(
        [{ transform: `translate3d(${offset}px,0,0)` }, { transform: `translate3d(${x}px,0,0)` }],
        { duration: ms, easing: settleEasing(), fill: 'forwards' },
      );
      try {
        await a.finished;
      } catch {
        // cancelled by a newer gesture: fall through to the final state
      }
      track.style.transform = `translate3d(${x}px,0,0)`;
      a.cancel();
    } else {
      track.style.transform = `translate3d(${x}px,0,0)`;
    }
    offset = x;
  }

  /** Back to idle: the current page alone, no transform. */
  function rest() {
    cancelAnimationFrame(raf);
    raf = 0;
    flushSync(() => (shown = null));
    track.style.transform = '';
    offset = 0;
  }

  function mountSide(side: -1 | 1) {
    const neighbourId = (side === -1 ? prev : next)?.id;
    if (!neighbourId || !currentId || shown?.some((s) => s.side === side)) return;
    shown = [...(shown ?? [{ id: currentId, side: 0 as const }]), { id: neighbourId, side }];
  }

  function reset() {
    gesture = null;
    pointer = -1;
    locked = false;
  }

  /** Stops following the finger; a drag already sideways springs back. */
  function abort() {
    const wasLocked = locked;
    reset();
    if (wasLocked) void springBack();
  }

  async function springBack() {
    settling = true;
    await slideTo(0);
    rest();
    settling = false;
  }

  async function commit(step: -1 | 1) {
    const target = step === 1 ? next : prev;
    if (!target) return void springBack();
    settling = true;
    lightTick();
    await slideTo(step === 1 ? -track.clientWidth : track.clientWidth);
    await router.navigate(moduleMemory.resume(target) as RoutePath, { instant: true });
    if (activeModuleId(router.pathname, entries) !== target.id) {
      // A leave guard (unsaved Settings) said no: the page we left comes back.
      await slideTo(0);
      rest();
    } else {
      // The neighbour is the current page now: drop the old one and the offset in one go.
      flushSync(() => (shown = null));
      track.style.transform = '';
      offset = 0;
    }
    settling = false;
  }

  function onpointerdown(e: PointerEvent) {
    // A first finger starts afresh: an id whose release was never seen must not outlive it.
    if (e.isPrimary) down.clear();
    down.add(e.pointerId);
    if (down.size > 1) return abort();
    if (e.pointerType !== 'touch' || !viewport.isPhone || settling) return;
    if (pagerBlocked(e.target, wrapper)) return;
    gesture = createPagerGesture({
      width: track.clientWidth,
      hasPrev: prev !== undefined,
      hasNext: next !== undefined,
    });
    pointer = e.pointerId;
    gesture.down(e.clientX, e.clientY, e.timeStamp);
  }

  function onpointermove(e: PointerEvent) {
    if (!gesture || e.pointerId !== pointer) return;
    // A slow frame (the neighbour mounting) merges several moves into one event: feed them all, so
    // the release speed sees the real trail rather than two samples.
    const trail = e.getCoalescedEvents?.() ?? [];
    for (const c of trail.slice(0, -1)) gesture.move(c.clientX, c.clientY, c.timeStamp);
    const r = gesture.move(e.clientX, e.clientY, e.timeStamp);
    if (r.phase === 'vertical') return reset();
    if (r.phase !== 'locked') return;
    locked = true;
    if (r.offset !== 0) mountSide(r.offset < 0 ? 1 : -1);
    paint(r.offset);
  }

  function onpointerup(e: PointerEvent) {
    down.delete(e.pointerId);
    if (!gesture || e.pointerId !== pointer) return;
    const step = gesture.up(e.clientX, e.clientY, e.timeStamp);
    const wasLocked = locked;
    reset();
    if (!wasLocked) return;
    clickGuardUntil = performance.now() + CLICK_GUARD_MS;
    if (step === 0) void springBack();
    else void commit(step);
  }

  function onpointercancel(e: PointerEvent) {
    down.delete(e.pointerId);
    if (e.pointerId === pointer) abort();
  }

  /** Releases anywhere (even outside the pager, or after capture moved) keep `down` honest. */
  function onwindowrelease(e: PointerEvent) {
    down.delete(e.pointerId);
  }

  function onclickcapture(e: MouseEvent) {
    if (performance.now() >= clickGuardUntil) return;
    e.preventDefault();
    e.stopPropagation();
  }

  // Back and Forward move the page under the drag: drop it where it is.
  function onpopstate() {
    reset();
    if (!settling) rest();
  }

  // Something took the touch over (a held Task row lifting): it is not ours any more.
  $effect(() => {
    wrapper.addEventListener(GESTURE_CLAIMED, abort);
    return () => wrapper.removeEventListener(GESTURE_CLAIMED, abort);
  });
</script>

<svelte:window {onpopstate} onpointerupcapture={onwindowrelease} onpointercancelcapture={onwindowrelease} />

<div
  bind:this={wrapper}
  role="presentation"
  class="flex min-h-0 flex-1 flex-col"
  {onpointerdown}
  {onpointermove}
  {onpointerup}
  {onpointercancel}
  onclickcapture={onclickcapture}
>
  <main class="flex min-h-0 flex-1 flex-col overflow-x-clip pt-[env(safe-area-inset-top)]">
    <div bind:this={track} class="relative min-h-0 flex-1">
      {#each slots as s (s.id)}
        {@const live = isLive(s.id)}
        {@const addr = live ? null : previewAddress(s.id)}
        {@const pathname = addr ? addr.pathname : router.pathname}
        <div
          data-pager-slot={s.id}
          class="absolute top-0 h-full w-full"
          style:left={s.side === 0 ? undefined : `${s.side * 100}%`}
          inert={!live}
          aria-hidden={live ? undefined : true}
        >
          {#key pathname}
            {@const fade = untrack(() => live)}
            <div class="h-full {fade ? 'route-fade' : ''}">
              <PageView
                moduleId={s.id || undefined}
                {pathname}
                search={addr ? addr.search : router.search}
                active={live}
                {scroll}
              />
            </div>
          {/key}
        </div>
      {/each}
    </div>
  </main>
  {@render bar()}
</div>
