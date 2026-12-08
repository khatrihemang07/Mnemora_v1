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
  import { cssTimeMs } from '../lib/css-time';
  import { GESTURE_CLAIMED, pagerBlocked } from '../lib/pager-guard';
  import { readCore } from '../lib/settings/core';
  import { settingsQuery } from '../lib/settings/queries';
  import { createPagerGesture, type PagerGesture } from '../lib/swipe';
  import { viewport } from '../lib/viewport.svelte';
  import { useEnabledModules } from './enabled.svelte';
  import { moduleMemory } from './module-memory.svelte';
  import { armOrder, byWalkOrder, refillAfterPromote, settleMount, withinReach } from './pager-slots';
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

  /**
   * How long after a settle the window is topped up: the page has to be at rest first. Short, because
   * after a commit only the one page two away is missing and this is the cheapest moment for it; the
   * touch hold-off below keeps it out of the next swipe.
   */
  const ARM_DELAY_MS = 250;
  /** No page is mounted this soon after a finger went down: the next swipe may be starting. */
  const TOUCH_QUIET_MS = 500;
  /**
   * Mount anyway this long after the step is due. One request with this timeout, never re-requested:
   * the phone's idle periods are 3-11 ms about every frame (below any useful minimum), so waiting for
   * a roomy one never ends. Two steps then take about ARM_DELAY_MS + 2 * IDLE_TIMEOUT_MS after a settle.
   */
  const IDLE_TIMEOUT_MS = 400;

  /** The pages in the track, each fixed to a side (-1 left, 0 centre, 1 right, ...). Null while idle. */
  let shown = $state<{ id: string; side: number }[] | null>(null);
  /**
   * Modules within two of the current one whose page is already mounted, off-screen and inert, so a
   * drag finds it ready and never mounts anything. Filled one page at a time while the browser is
   * idle (nearest first), pruned to the same window.
   */
  let armed = $state<string[]>([]);
  /**
   * How long an armed page keeps its layout after it mounts. Its first landing and measuring (the
   * Journal on Today, a list sizing its rows) need real layout; only then may a page two away be
   * skipped with `content-visibility: hidden`.
   */
  const LAYOUT_GRACE_MS = 1500;
  /** Armed pages whose first layout is done: those two or more away may now be hidden. */
  let laidOut = $state<string[]>([]);
  const layoutTimers = new Map<string, number>();
  $effect(() => {
    const now = [...armed];
    untrack(() => {
      const pruned = laidOut.filter((id) => now.includes(id));
      if (pruned.length !== laidOut.length) laidOut = pruned;
      for (const [id, timer] of layoutTimers) {
        if (now.includes(id)) continue;
        clearTimeout(timer);
        layoutTimers.delete(id);
      }
      for (const id of now) {
        if (laidOut.includes(id) || layoutTimers.has(id)) continue;
        layoutTimers.set(
          id,
          window.setTimeout(() => {
            layoutTimers.delete(id);
            laidOut = [...new Set([...laidOut, id])];
          }, LAYOUT_GRACE_MS),
        );
      }
    });
  });
  $effect(() => () => layoutTimers.forEach(clearTimeout));
  const idleSlots = $derived.by(() => {
    const centre = { id: currentId ?? '', side: 0 };
    if (at === -1) return [centre];
    const rest = armed.flatMap((id) => {
      const i = walk.indexOf(id);
      return i === -1 || id === currentId ? [] : [{ id, side: i - at }];
    });
    return [centre, ...rest];
  });
  // Always in walk order: moving a mounted page's element in the DOM would reset its scroll.
  const slots = $derived(byWalkOrder(shown ?? idleSlots));
  /** The idle centre page is always live, even when no Module owns the path (it then draws the router's address). */
  const isLive = (id: string) => id === currentId || (currentId === undefined && id === '');

  /** Where a neighbour's page stands while it is previewed: its Module's last place. */
  function previewAddress(id: string) {
    const entry = entryOf(id);
    return splitPath(entry ? moduleMemory.resume(entry) : '/');
  }

  // The window's pages (the current Module and two on each side) are mounted while the browser is
  // idle (code first, then one page per step: nearest first, the side the last swipe was heading to
  // first), so a drag finds them ready: mounting one inside the drag stalls its first frames. Never
  // while a finger is down or just was; at the first idle period, or at the latest IDLE_TIMEOUT_MS
  // after the step is due.
  $effect(() => {
    const wanted = armOrder(walk, currentId ?? '', lastStep);
    let timer = 0;
    let idleHandle = 0;
    let stopped = false;
    /** Pages that failed to load this round: skipped so one bad page does not stop the rest. */
    const failedIds = new Set<string>();
    const idle = (f: () => void) => {
      if (!window.requestIdleCallback) {
        timer = window.setTimeout(f, 200);
        return;
      }
      idleHandle = window.requestIdleCallback(() => f(), { timeout: IDLE_TIMEOUT_MS });
    };
    const later = (ms: number) => {
      timer = window.setTimeout(() => idle(step), ms);
    };
    async function step() {
      if (stopped) return;
      // A finger is down or a settle is running: not now.
      if (locked || settling || pending || down.size > 0) return later(ARM_DELAY_MS);
      const quiet = lastTouchAt + TOUCH_QUIET_MS - performance.now();
      if (quiet > 0) return later(quiet);
      const keep = new Set(wanted);
      const kept = untrack(() => armed).filter((id) => keep.has(id));
      if (kept.length !== untrack(() => armed).length) armed = kept;
      const missingId = wanted.find((id) => !kept.includes(id) && !failedIds.has(id));
      const missing = entryOf(missingId);
      if (!missing) return;
      const ok = await loadPage(splitPath(moduleMemory.resume(missing)).pathname);
      if (stopped) return;
      if (!ok) {
        failedIds.add(missing.id);
        return later(0);
      }
      armed = [...untrack(() => armed), missing.id];
      later(0);
    }
    later(ARM_DELAY_MS);
    return () => {
      stopped = true;
      clearTimeout(timer);
      if (idleHandle) window.cancelIdleCallback?.(idleHandle);
    };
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
  /** The way the last swipe went (-1 back, 1 on): that neighbour is mounted first. */
  let lastStep: -1 | 0 | 1 = 0;
  /** When a finger last went down on the pager. */
  let lastTouchAt = 0;
  /** The running settle's animation, so a touch can finish it at once. */
  let anim: Animation | null = null;
  /** A finger that went down during a settle: its gesture starts when the settle has ended. */
  let pending: { id: number; points: { x: number; y: number; t: number }[] } | null = null;

  /** The easing token, read like `--dur` so Reduce motion and theme changes reach the settle. */
  const settleEasing = () =>
    getComputedStyle(document.documentElement).getPropertyValue('--ease').trim() || 'ease-out';

  // `--dur` is a CSS time (`.14s`), not a bare number of milliseconds.
  const settleMs = () =>
    cssTimeMs(getComputedStyle(document.documentElement).getPropertyValue('--dur')) * SETTLE_DURS;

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
      anim = a;
      try {
        await a.finished;
      } catch {
        // cancelled: fall through to the final state
      }
      // The end state goes in before the animation leaves, so no frame shows the page elsewhere.
      track.style.transform = `translate3d(${x}px,0,0)`;
      a.cancel();
      if (anim === a) anim = null;
    } else {
      track.style.transform = `translate3d(${x}px,0,0)`;
    }
    offset = x;
  }

  /** Every page in the window that is mounted: the armed ones and those in the frozen track. */
  const mountedIds = () => [...new Set([...untrack(() => armed), ...(shown ?? []).map((s) => s.id)])];

  const frame = () => new Promise<void>((done) => requestAnimationFrame(() => done()));

  /**
   * Mounts `id` into the frozen track while the settle `a` runs, ignoring the touch hold-off: two frames
   * in, so the slide has started. Skipped if a touch caught the settle or it ended meanwhile.
   */
  async function mountDuringSettle(id: string, a: Animation) {
    const entry = entryOf(id);
    if (!entry) return;
    const side = walk.indexOf(id) - at;
    await frame();
    await frame();
    if (anim !== a || a.playState !== 'running' || !shown || down.size > 0) return;
    if (!(await loadPage(splitPath(moduleMemory.resume(entry)).pathname))) return;
    if (anim !== a || a.playState !== 'running' || !shown || down.size > 0) return;
    shown = [...shown, { id, side }];
  }

  /** No settle carried the mount (Reduce motion, or the slide was skipped): it is mounted right after the promote. */
  async function mountAfterPromote(id: string, since: number) {
    const entry = entryOf(id);
    if (!entry) return;
    // Any touch since the commit (or one still down) leaves the page to the idle arming.
    const busy = () => locked || settling || pending || down.size > 0 || lastTouchAt >= since;
    if (busy()) return;
    await frame();
    if (busy()) return;
    if (!(await loadPage(splitPath(moduleMemory.resume(entry)).pathname))) return;
    if (busy() || armed.includes(id)) return;
    armed = [...armed, id];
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
    // The track is frozen as it stands (the armed neighbours are already in it); a neighbour that
    // was not ready in time is mounted now, as before.
    const base = shown ?? idleSlots;
    const neighbourId = (side === -1 ? prev : next)?.id;
    if (!neighbourId || !currentId || base.some((s) => s.side === side)) {
      shown = base;
      return;
    }
    shown = [...base, { id: neighbourId, side }];
  }

  function reset() {
    gesture = null;
    pointer = -1;
    locked = false;
    pending = null;
  }

  /** A settle is over; a finger that caught it takes over from the page's end state. */
  function endSettle() {
    settling = false;
    const p = pending;
    pending = null;
    if (!p || !down.has(p.id) || !viewport.isPhone) return;
    const [first, ...rest] = p.points;
    if (!first) return;
    begin(p.id, first.x, first.y, first.t);
    follow(rest);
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
    endSettle();
  }

  async function commit(step: -1 | 1) {
    const target = step === 1 ? next : prev;
    if (!target) return void springBack();
    lastStep = step;
    settling = true;
    const startedAt = performance.now();
    lightTick();
    const sliding = slideTo(step === 1 ? -track.clientWidth : track.clientWidth);
    // The settle runs on the compositor, so the page the window is missing is mounted under it: the
    // slide keeps moving while the main thread is busy, and no drag is in progress.
    const refill = settleMount(walk, currentId ?? '', step, mountedIds());
    // slideTo sets `anim` before its first await: unset means no settle ran.
    const hadSettle = anim !== null;
    if (refill !== undefined && anim) void mountDuringSettle(refill, anim);
    await sliding;
    await router.navigate(moduleMemory.resume(target) as RoutePath, { instant: true });
    if (activeModuleId(router.pathname, entries) !== target.id) {
      // A leave guard (unsaved Settings) said no: the page we left comes back.
      await slideTo(0);
      rest();
    } else {
      // The neighbour is the current page now. Everything in the track stays mounted (the page we
      // left is a neighbour again) and the offset goes in the same frame. Only pages now more than
      // two away are dropped (a mount is the costly part; an unmount is cheap); the one newly two
      // away in the direction of travel is mounted by the arming step, not here.
      const mounted = [...new Set([...armed, ...(shown ?? []).map((s) => s.id)])];
      armed = withinReach(walk, target.id, mounted).filter((id) => id !== target.id);
      flushSync(() => (shown = null));
      track.style.transform = '';
      offset = 0;
      const caught = lastTouchAt >= startedAt;
      if (refill !== undefined && refillAfterPromote({ refill, armed, hadSettle, caught })) {
        void mountAfterPromote(refill, startedAt);
      }
    }
    endSettle();
  }

  function onpointerdown(e: PointerEvent) {
    // A first finger starts afresh: an id whose release was never seen must not outlive it.
    if (e.isPrimary) down.clear();
    down.add(e.pointerId);
    if (down.size > 1) return abort();
    if (e.pointerType !== 'touch' || !viewport.isPhone) return;
    lastTouchAt = performance.now();
    if (pagerBlocked(e.target, wrapper)) return;
    if (settling) {
      // A touch catches the page mid-settle: it jumps to where it was going (no blink), and the
      // gesture starts from there as soon as the move is complete.
      // The page it lands on is not the one that was under the finger: its tail click is dropped.
      clickGuardUntil = performance.now() + CLICK_GUARD_MS;
      pending = { id: e.pointerId, points: [{ x: e.clientX, y: e.clientY, t: e.timeStamp }] };
      anim?.finish();
      return;
    }
    begin(e.pointerId, e.clientX, e.clientY, e.timeStamp);
  }

  function begin(id: number, x: number, y: number, t: number) {
    gesture = createPagerGesture({
      width: track.clientWidth,
      hasPrev: prev !== undefined,
      hasNext: next !== undefined,
    });
    pointer = id;
    gesture.down(x, y, t);
  }

  /** Feeds finger positions to the gesture; the last one moves the track. */
  function follow(points: { x: number; y: number; t: number }[]) {
    if (!gesture) return;
    let r: ReturnType<PagerGesture['move']> | undefined;
    for (const p of points) {
      r = gesture.move(p.x, p.y, p.t);
      if (r.phase === 'vertical') return reset();
    }
    if (r?.phase !== 'locked') return;
    locked = true;
    if (r.offset !== 0) mountSide(r.offset < 0 ? 1 : -1);
    paint(r.offset);
  }

  function onpointermove(e: PointerEvent) {
    const waiting = pending?.id === e.pointerId;
    if (!waiting && (!gesture || e.pointerId !== pointer)) return;
    // A slow frame (the neighbour mounting) merges several moves into one event: feed them all, so
    // the release speed sees the real trail rather than two samples.
    const trail = e.getCoalescedEvents?.() ?? [];
    const points = [...trail.slice(0, -1), e].map((c) => ({ x: c.clientX, y: c.clientY, t: c.timeStamp }));
    if (pending && waiting) pending.points.push(...points);
    else follow(points);
  }

  function onpointerup(e: PointerEvent) {
    down.delete(e.pointerId);
    if (pending?.id === e.pointerId) {
      pending = null;
      clickGuardUntil = performance.now() + CLICK_GUARD_MS;
    }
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
    if (pending?.id === e.pointerId) pending = null;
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
  <!-- touch-pan-y: a touch that lands here (an inert neighbour slot lets it through mid-settle) must
         keep the pager's touch-action, or Chrome takes it for a native pan and cancels it. -->
    <main class="flex min-h-0 flex-1 touch-pan-y flex-col overflow-x-clip pt-[env(safe-area-inset-top)]">
    <div bind:this={track} class="relative min-h-0 flex-1" style:will-change={shown ? 'transform' : undefined}>
      {#each slots as s (s.id)}
        {@const live = isLive(s.id)}
        {@const addr = live ? null : previewAddress(s.id)}
        {@const pathname = addr ? addr.pathname : router.pathname}
        <div
          data-pager-slot={s.id}
          class="absolute top-0 h-full w-full"
          style:left={s.side === 0 ? undefined : `${s.side * 100}%`}
          style:content-visibility={Math.abs(s.side) >= 2 && laidOut.includes(s.id) ? 'hidden' : undefined}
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
