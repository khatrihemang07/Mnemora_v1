<!--
  PhoneMenu: the phone's short menu of choices, hung above the chip or row that opened it. It never
  takes focus, so the on-screen keyboard stays up (unlike `Menu`, which focuses its items). It unrolls
  from the anchor and fades out. A clear shield behind it takes the whole outside tap or swipe: that
  only closes the menu, nothing under it is pressed or moved. Android Back and Esc close it first. It
  nests inside a `Sheet`. `over` hangs the menu above another element's top edge (the Quick add card)
  while still lining up with `anchor`; a long list scrolls within the room above. Rows are
  `PhoneMenuRow`s; the caller closes on a pick.
-->

<script lang="ts">
  import { Popover } from 'bits-ui';
  import type { Snippet } from 'svelte';
  import { closeOnBack } from '../router/back-button.svelte';
  import { cssPx } from './css-px';
  import { MENU_EDGE_PX, MENU_GAP_PX, menuMaxHeight, menuOriginX } from './phone-menu';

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

  /** A finger that moved this far (px) on the shield was swiping: no click follows, so it closes on release. */
  const SWIPE_PX = 8;

  closeOnBack(() => open, () => (open = false));

  const rect = () => {
    const a = anchor?.getBoundingClientRect() ?? new DOMRect();
    const top = over?.getBoundingClientRect().top ?? a.top;
    return DOMRect.fromRect({ x: a.x, y: top, width: a.width, height: a.bottom - top });
  };

  let maxHeight = $state(0);
  let safeTop = $state(0);
  $effect.pre(() => {
    if (!open) return;
    const inset = cssPx('env(safe-area-inset-top)');
    safeTop = inset;
    maxHeight = menuMaxHeight(rect().top, inset);
  });

  // Known only once Bits has placed the menu: read as the unroll starts, before its first paint. The
  // wrapper Bits positions is not scaled, so its left edge is the menu's.
  let originX = $state<number | null>(null);
  function onanimationstart(e: AnimationEvent) {
    const panel = e.currentTarget as HTMLElement;
    if (e.target !== panel || panel.dataset.state !== 'open' || !anchor || !panel.parentElement) return;
    const a = anchor.getBoundingClientRect();
    originX = menuOriginX(a.x + a.width / 2, panel.parentElement.getBoundingClientRect().left, panel.offsetWidth);
  }

  // Focus stays where it is (the title keeps the keyboard): a press never takes it.
  const keep = (e: Event) => e.preventDefault();

  let start = { x: 0, y: 0 };
  function onpointerdown(e: PointerEvent) {
    e.preventDefault();
    start = { x: e.clientX, y: e.clientY };
  }
  function onpointerup(e: PointerEvent) {
    if (Math.hypot(e.clientX - start.x, e.clientY - start.y) > SWIPE_PX) open = false;
  }
</script>

<Popover.Root bind:open>
  <Popover.Portal>
    <Popover.Overlay
      data-phone-menu
      class="fixed inset-0 z-[60] touch-none"
      {onpointerdown}
      {onpointerup}
      onmousedown={keep}
      onclick={() => (open = false)}
    />
    <Popover.Content
      customAnchor={{ getBoundingClientRect: rect }}
      side="top"
      {align}
      sideOffset={MENU_GAP_PX}
      collisionPadding={{ top: safeTop + MENU_EDGE_PX, bottom: MENU_EDGE_PX, left: MENU_EDGE_PX, right: MENU_EDGE_PX }}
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
        <div role="menu" aria-label={label} style:max-height="{maxHeight}px" class="flex flex-col overflow-y-auto overscroll-contain py-2">
          {@render children()}
        </div>
      </div>
    </Popover.Content>
  </Popover.Portal>
</Popover.Root>
