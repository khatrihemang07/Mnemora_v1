<!--
  PhoneMenu: the phone's short menu of choices, hung above the chip or row that opened it. It never
  takes focus, so the on-screen keyboard stays up (unlike `Menu`, which focuses its items). It unrolls
  from the anchor and fades out. A clear shield behind it takes the whole outside tap or swipe: that
  only closes the menu, nothing under it is pressed or moved. Android Back and Esc close it first. It
  nests inside a `Sheet`. `over` hangs the menu above another element's top edge (the Quick add card)
  while still lining up with `anchor`; a long list scrolls within the room above. Rows are the
  caller's buttons (`role="menuitem…"`, class `PHONE_MENU_ROW`); the caller closes on a pick.
-->
<script lang="ts" module>
  /** A row of a PhoneMenu. */
  export const PHONE_MENU_ROW =
    'flex min-h-12 w-full flex-none cursor-pointer items-center gap-3.5 px-5 text-left text-md text-ink active:bg-active';
</script>

<script lang="ts">
  import { Popover } from 'bits-ui';
  import type { Snippet } from 'svelte';
  import { closeOnBack } from '../router/back-button.svelte';
  import { cssPx } from './css-px';
  import { MENU_EDGE_PX, MENU_GAP_PX, menuMaxHeight } from './phone-menu';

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
    safeTop = cssPx('env(safe-area-inset-top)');
    maxHeight = menuMaxHeight(rect().top, safeTop);
  });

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
      class="z-[60] flex w-max max-w-[min(21rem,calc(100vw-1rem))] min-w-52 flex-col overflow-hidden rounded-md bg-pop shadow-pop outline-none"
    >
      <div role="menu" aria-label={label} style:max-height="{maxHeight}px" class="flex flex-col overflow-y-auto overscroll-contain py-2">
        {@render children()}
      </div>
    </Popover.Content>
  </Popover.Portal>
</Popover.Root>
