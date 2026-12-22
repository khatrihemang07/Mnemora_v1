<!--
  PriorityMenu: the four Priorities next to `anchor`: P1 red, P2 amber and P3 violet flags, P4 (no
  priority) outlined. A menu on desktop, a floating card listing "Priority 1" to "Priority 4" with
  their flags and a tick on the current one (the keys 1 to 4 pick without being shown), a bottom Sheet on a phone with the four as equal square tiles (a filled flag and "P1"; the current one has a
  stronger border and a lighter fill), where a tap applies and closes. With `phoneMenu` (the capture box) a
  phone instead gets a PhoneMenu above the chip, keeping the keyboard: "Priority 1" to "Priority 4" with
  their flags, no tick. `current` is ticked; `onpick` gets 1 to 4.
-->
<script lang="ts">
  import Flag from '~icons/lucide/flag';
  import PhoneMenu from '../../lib/ui/PhoneMenu.svelte';
  import PhoneMenuRow from '../../lib/ui/PhoneMenuRow.svelte';
  import Menu, { type MenuAnchor, type MenuItem } from '../../lib/ui/Menu.svelte';
  import Sheet from '../../lib/ui/Sheet.svelte';
  import SheetHeading from '../../lib/ui/SheetHeading.svelte';
  import { viewport } from '../../lib/viewport.svelte';
  import { PRIORITY_NAMES } from './tasks';

  interface Props {
    open: boolean;
    anchor: MenuAnchor | null;
    current: number;
    onpick: (priority: number) => void;
    returnFocus?: HTMLElement | null;
    /** On a phone, a menu above the chip instead of the sheet. */
    phoneMenu?: boolean;
    /** The phone menu hangs above this element's top edge (the Quick add card). */
    over?: HTMLElement | null;
  }
  let {
    open = $bindable(),
    anchor,
    current,
    onpick,
    returnFocus = null,
    phoneMenu = false,
    over = null,
  }: Props = $props();

  const TONES = ['text-danger', 'text-warning', 'text-accent', 'text-faint'];
  const TILE_BORDER = ['border-danger', 'border-warning', 'border-accent'];

  const items = $derived<MenuItem[]>(
    [1, 2, 3, 4].map((p) => ({
      label: `Priority ${p}`,
      icon: Flag,
      // Lucide sets fill="none" on the path itself, so the fill must target the path.
      iconClass: `${TONES[p - 1]} ${p === 4 ? '' : '[&_path]:[fill:currentColor]'}`,
      shortcut: String(p),
      checked: current === p,
      onselect: () => onpick(p),
    })),
  );

  function pick(priority: number) {
    open = false;
    onpick(priority);
  }
</script>

{#snippet flag(p: number)}
  <Flag class="size-5 shrink-0 {TONES[p - 1]} {p === 4 ? '' : '[&_path]:[fill:currentColor]'}" />
{/snippet}

{#if viewport.isPhone && phoneMenu}
  <PhoneMenu bind:open anchor={anchor instanceof HTMLElement ? anchor : null} {over} label="Priority">
    {#each [1, 2, 3, 4] as p (p)}
      <PhoneMenuRow checked={current === p} onclick={() => pick(p)}>
        {@render flag(p)}
        <span>Priority {p}</span>
      </PhoneMenuRow>
    {/each}
  </PhoneMenu>
{:else if viewport.isPhone}
  <Sheet {open} title="Priority" bare onclose={() => (open = false)}>
    <div class="px-2 pt-5 pb-3">
      <SheetHeading class="px-3.5">Priority</SheetHeading>
      <div class="grid grid-cols-4 gap-3 px-3.5 pt-1 pb-4" role="listbox" aria-label="Priority">
        {#each [1, 2, 3, 4] as p (p)}
          <button
            type="button"
            role="option"
            aria-selected={current === p}
            aria-label={PRIORITY_NAMES[p]}
            onclick={() => pick(p)}
            class="flex aspect-[1/1.06] cursor-pointer flex-col items-center justify-center gap-2.5 rounded-lg border text-base text-ink transition-colors duration-(--dur) ease-out
              {current === p ? 'border-2 bg-active ' + (p === 4 ? 'border-muted' : TILE_BORDER[p - 1]) : 'border-line-strong bg-surface-2 active:bg-active'}"
          >
            <Flag class="size-7 {TONES[p - 1]} {p === 4 ? '' : '[&_path]:[fill:currentColor]'}" />
            <span>P{p}</span>
          </button>
        {/each}
      </div>
    </div>
  </Sheet>
{:else}
  <Menu bind:open {anchor} {items} label="Priority" {returnFocus} pickByKey hideShortcuts />
{/if}
