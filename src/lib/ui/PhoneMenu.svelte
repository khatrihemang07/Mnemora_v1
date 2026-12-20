<!--
  PhoneMenu: the phone's short menu of choices, hung above the chip or row that opened it (below it when
  above is cramped). It never takes focus, so the on-screen keyboard stays up (unlike `Menu`, which
  focuses its items). It unrolls from the anchor and fades out. A clear shield behind it takes the whole
  outside tap, long press or swipe: that only closes the menu, nothing under it is pressed or moved.
  Android Back and Esc close it first. It opens with the checked row in view and nests inside a `Sheet`.
  `over` hangs the menu above another element's top edge (the Quick add card) while still lining up with
  `anchor`; a long list scrolls within its side's room. Rows are `PhoneMenuRow`s; the caller closes on a
  pick.
-->

<script lang="ts">
  import { Popover } from 'bits-ui';
  import type { Snippet } from 'svelte';
  import { keyboard } from '../keyboard.svelte';
  import { closeOnBack } from '../router/back-button.svelte';
  import { cssPx } from './css-px';
  import { MENU_EDGE_PX, MENU_GAP_PX, menuOriginX, menuPlacement } from './phone-menu';

  interface Props {
    open: boolean;
    anchor: HTMLElement | null;
    /** Names the menu for screen readers. */
    label: string;
    align?: 'start' | 'center' | 'end';
    over?: HTMLElement | null;
    children: Snippet;
  }
  let { open = $bindable(), anchor, label, align = 'center', over = null, children }: Props = $props();

  /** A finger that moved this far (px) or stayed this long (ms) on the shield gets no click: it closes on release. */
  const SWIPE_PX = 8;
  const HELD_MS = 400;

  closeOnBack(() => open, () => (open = false));

  const rect = () => {
    const a = anchor?.getBoundingClientRect() ?? new DOMRect();
    const top = over?.getBoundingClientRect().top ?? a.top;
    return DOMRect.fromRect({ x: a.x, y: top, width: a.width, height: a.bottom - top });
  };

  // Esc is the menu's before anyone else's (a title field would otherwise close its card with it).
  $effect(() => {
    if (!open) return;
    const onkey = (e: KeyboardEvent) => {
      if (e.key !== 'Escape') return;
      e.preventDefault();
      e.stopImmediatePropagation();
      open = false;
    };
    window.addEventListener('keydown', onkey, true);
    return () => window.removeEventListener('keydown', onkey, true);
  });

  let side = $state<'top' | 'bottom'>('top');
  let maxHeight = $state(0);
  let padding = $state({ top: MENU_EDGE_PX, bottom: MENU_EDGE_PX });
  $effect.pre(() => {
    if (!open) return;
    const safeTop = cssPx('env(safe-area-inset-top)');
    const navBar = keyboard.open ? 0 : cssPx('env(safe-area-inset-bottom)');
    const viewBottom = window.innerHeight - (keyboard.open ? keyboard.inset : navBar);
    const r = rect();
    const placed = menuPlacement({ top: r.top, bottom: r.bottom, safeTop, viewBottom });
    side = placed.side;
    maxHeight = placed.maxHeight;
    // Bits measures collisions against the visual viewport, which the keyboard has already shortened.
    padding = { top: safeTop + MENU_EDGE_PX, bottom: navBar + MENU_EDGE_PX };
  });

  // Known only once Bits has placed the menu: read as the unroll starts, before its first paint. The
  // wrapper Bits positions is not scaled, so its left edge is the menu's.
  let originX = $state<number | null>(null);
  function onanimationstart(e: AnimationEvent) {
    const panel = e.currentTarget as HTMLElement;
    if (e.target !== panel || panel.dataset.state !== 'open' || !anchor || !panel.parentElement) return;
    const a = anchor.getBoundingClientRect();
    originX = menuOriginX(a.x + a.width / 2, panel.parentElement.getBoundingClientRect().left, panel.offsetWidth);
    const rows = panel.querySelector<HTMLElement>('[role="menu"]');
    const checked = rows?.querySelector<HTMLElement>('[aria-checked="true"]');
    if (rows && checked) rows.scrollTop = checked.offsetTop - (rows.clientHeight - checked.offsetHeight) / 2;
  }

  // Focus stays where it is (the title keeps the keyboard): a press never takes it.
  const keep = (e: Event) => e.preventDefault();

  let start = { x: 0, y: 0, t: 0 };
  function onpointerdown(e: PointerEvent) {
    e.preventDefault();
    start = { x: e.clientX, y: e.clientY, t: e.timeStamp };
  }
  function onpointerup(e: PointerEvent) {
    const moved = Math.hypot(e.clientX - start.x, e.clientY - start.y) > SWIPE_PX;
    if (moved || e.timeStamp - start.t > HELD_MS) open = false;
  }
  // The long press itself closes, without waiting for the finger to lift.
  function oncontextmenu(e: Event) {
    e.preventDefault();
    open = false;
  }
</script>

<Popover.Root bind:open>
  <Popover.Portal>
    <Popover.Overlay
      data-phone-menu
      data-editor-popup
      class="fixed inset-0 z-[60] touch-none"
      {onpointerdown}
      {onpointerup}
      onpointercancel={() => (open = false)}
      {oncontextmenu}
      onmousedown={keep}
      onclick={() => (open = false)}
    />
    <Popover.Content
      customAnchor={{ getBoundingClientRect: rect }}
      {side}
      {align}
      sideOffset={MENU_GAP_PX}
      collisionPadding={{ ...padding, left: MENU_EDGE_PX, right: MENU_EDGE_PX }}
      aria-label={label}
      data-phone-menu
      data-editor-popup
      trapFocus={false}
      interactOutsideBehavior="ignore"
      onOpenAutoFocus={keep}
      onCloseAutoFocus={keep}
      onFocusOutside={keep}
      onpointerdown={keep}
      onmousedown={keep}
      {onanimationstart}
      style={originX === null ? undefined : `--menu-x: ${originX}px`}
      class="z-[60] flex w-max max-w-[min(21rem,calc(100vw-1rem))] min-w-52 flex-col overflow-hidden rounded-md bg-pop shadow-pop outline-none"
    >
      <div data-phone-menu-reveal class="flex flex-col">
        <div role="menu" aria-label={label} style:max-height="{maxHeight}px" class="relative flex flex-col overflow-y-auto overscroll-contain py-2">
          {@render children()}
        </div>
      </div>
    </Popover.Content>
  </Popover.Portal>
</Popover.Root>
